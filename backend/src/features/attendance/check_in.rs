use std::time::Duration;

use axum::{extract::State, http::StatusCode, Json};
use sea_orm::{ActiveModelTrait, ColumnTrait, EntityTrait, QueryFilter, Set};
use uuid::Uuid;

use crate::db::entities::attendances;
use crate::features::attendance::dto::{AttendanceCoordinateRequest, AttendanceRecordDto};
use crate::features::attendance::validation::{
    compute_check_in_status, school_local_now, validate_geofence,
};
use crate::features::school_settings::get_settings::load_school_settings;
use crate::shared::auth::CurrentUser;
use crate::shared::error::{AppError, AppResult};
use crate::shared::state::{AppState, AttendanceEvent};

pub async fn check_in(
    State(state): State<AppState>,
    user: CurrentUser,
    Json(payload): Json<AttendanceCoordinateRequest>,
) -> AppResult<(StatusCode, Json<AttendanceRecordDto>)> {
    user.require_can_attend()?;

    state
        .rate_limiter
        .check(
            &format!("attendance_in:{}", user.id),
            15,
            Duration::from_secs(60),
        )
        .await?;

    let settings = load_school_settings(&state.db).await?;
    let local_now = school_local_now(&settings)?;
    let today = local_now.date_naive();
    let local_time = local_now.time();

    let (distance_m, geofence_bypassed) = validate_geofence(&settings, &payload)?;

    if let Some(existing) = attendances::Entity::find()
        .filter(attendances::Column::UserId.eq(user.id))
        .filter(attendances::Column::AttendanceDate.eq(today))
        .one(&state.db)
        .await?
    {
        if existing.check_in_at.is_some() {
            return Err(AppError::conflict(
                "ALREADY_CHECKED_IN",
                "Anda sudah melakukan check-in hari ini.",
            ));
        }
    }

    let (status, late_minutes) = compute_check_in_status(local_time, settings.check_in_deadline);
    let record = attendances::ActiveModel {
        id: Set(Uuid::now_v7()),
        user_id: Set(user.id),
        attendance_date: Set(today),
        check_in_at: Set(Some(local_now)),
        check_out_at: Set(None),
        check_in_lat: Set(Some(payload.latitude)),
        check_in_lng: Set(Some(payload.longitude)),
        check_in_distance_m: Set(Some((distance_m * 10.0).round() / 10.0)),
        check_out_lat: Set(None),
        check_out_lng: Set(None),
        check_out_distance_m: Set(None),
        status: Set(status),
        late_minutes: Set(late_minutes),
        geofence_bypassed: Set(geofence_bypassed),
        created_at: Set(local_now),
        updated_at: Set(local_now),
    };

    let inserted = match record.insert(&state.db).await {
        Ok(m) => m,
        Err(err) => {
            let msg = err.to_string();
            if msg.contains("uq_user_attendance_date") || msg.contains("duplicate key") {
                return Err(AppError::conflict(
                    "ALREADY_CHECKED_IN",
                    "Anda sudah melakukan check-in hari ini.",
                ));
            }
            return Err(err.into());
        }
    };

    tracing::info!(
        user_id = %user.id,
        attendance_id = %inserted.id,
        status = ?inserted.status,
        late_minutes = inserted.late_minutes,
        distance_m = ?inserted.check_in_distance_m,
        geofence_bypassed = inserted.geofence_bypassed,
        "Teacher check-in recorded"
    );

    let _ = state.sse_tx.send(AttendanceEvent {
        event_type: "CHECK_IN".to_string(),
        user_id: user.id,
        full_name: user.full_name,
        status: inserted.status,
        timestamp: local_now,
        late_minutes: inserted.late_minutes,
        geofence_bypassed: inserted.geofence_bypassed,
    });

    Ok((StatusCode::CREATED, Json(AttendanceRecordDto::from(inserted))))
}
