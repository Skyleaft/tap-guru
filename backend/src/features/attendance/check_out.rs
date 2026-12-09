use std::time::Duration;

use axum::{extract::State, Json};
use sea_orm::{ActiveModelTrait, ColumnTrait, EntityTrait, QueryFilter, Set};

use crate::db::entities::attendances;
use crate::features::attendance::dto::{AttendanceCoordinateRequest, AttendanceRecordDto};
use crate::features::attendance::validation::{school_local_now, validate_geofence};
use crate::features::school_settings::get_settings::load_school_settings;
use crate::shared::auth::CurrentUser;
use crate::shared::error::{AppError, AppResult};
use crate::shared::state::{AppState, AttendanceEvent};

pub async fn check_out(
    State(state): State<AppState>,
    user: CurrentUser,
    Json(payload): Json<AttendanceCoordinateRequest>,
) -> AppResult<Json<AttendanceRecordDto>> {
    user.require_can_attend()?;

    state
        .rate_limiter
        .check(
            &format!("attendance_out:{}", user.id),
            15,
            Duration::from_secs(60),
        )
        .await?;

    let settings = load_school_settings(&state.db).await?;
    let local_now = school_local_now(&settings)?;
    let today = local_now.date_naive();

    let (distance_m, geofence_bypassed) = validate_geofence(&settings, &payload)?;

    let existing = attendances::Entity::find()
        .filter(attendances::Column::UserId.eq(user.id))
        .filter(attendances::Column::AttendanceDate.eq(today))
        .one(&state.db)
        .await?
        .ok_or_else(|| {
            AppError::bad_request(
                "NOT_CHECKED_IN",
                "Anda belum melakukan check-in hari ini.",
            )
        })?;

    if existing.check_out_at.is_some() {
        return Err(AppError::conflict(
            "ALREADY_CHECKED_OUT",
            "Anda sudah melakukan check-out hari ini.",
        ));
    }

    let current_bypassed = existing.geofence_bypassed || geofence_bypassed;
    let mut active: attendances::ActiveModel = existing.into();
    active.check_out_at = Set(Some(local_now));
    active.check_out_lat = Set(Some(payload.latitude));
    active.check_out_lng = Set(Some(payload.longitude));
    active.check_out_distance_m = Set(Some((distance_m * 10.0).round() / 10.0));
    active.geofence_bypassed = Set(current_bypassed);
    active.updated_at = Set(local_now);

    let updated = active.update(&state.db).await?;

    tracing::info!(
        user_id = %user.id,
        attendance_id = %updated.id,
        distance_m = ?updated.check_out_distance_m,
        geofence_bypassed = updated.geofence_bypassed,
        "Teacher check-out recorded"
    );

    let _ = state.sse_tx.send(AttendanceEvent {
        event_type: "CHECK_OUT".to_string(),
        user_id: user.id,
        full_name: user.full_name,
        status: updated.status,
        timestamp: local_now,
        late_minutes: updated.late_minutes,
        geofence_bypassed: updated.geofence_bypassed,
    });

    Ok(Json(AttendanceRecordDto::from(updated)))
}
