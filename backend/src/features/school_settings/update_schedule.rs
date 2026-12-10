use axum::{extract::State, Json};
use chrono::Utc;
use chrono_tz::Tz;
use sea_orm::{ActiveModelTrait, Set, TransactionTrait};
use serde_json::json;

use crate::db::entities::school_settings;
use crate::db::entities::sea_orm_active_enums::UserRole;
use crate::features::school_settings::dto::{SchoolSettingsResponse, UpdateScheduleRequest};
use crate::features::school_settings::get_settings::load_school_settings;
use crate::shared::audit::write_audit_log;
use crate::shared::auth::CurrentUser;
use crate::shared::error::{AppError, AppResult};
use crate::shared::state::AppState;

pub async fn update_schedule(
    State(state): State<AppState>,
    user: CurrentUser,
    Json(payload): Json<UpdateScheduleRequest>,
) -> AppResult<Json<SchoolSettingsResponse>> {
    user.require_roles(&[UserRole::Operator, UserRole::Admin])?;

    let tz_str = payload.timezone.trim();
    if tz_str.parse::<Tz>().is_err() {
        return Err(AppError::bad_request(
            "INVALID_TIMEZONE",
            "Zona waktu IANA tidak valid (contoh: Asia/Jakarta).",
        ));
    }

    if payload.check_in_deadline < payload.check_in_start
        || payload.check_out_start <= payload.check_in_deadline
    {
        return Err(AppError::bad_request(
            "INVALID_SCHEDULE",
            "Jam mulai absen, batas terlambat, dan jam pulang tidak konsisten.",
        ));
    }

    let txn = state.db.begin().await?;
    let existing = load_school_settings(&txn).await?;

    let working_days = match payload.working_days {
        Some(days) => {
            let mut normalized = days;
            normalized.sort_unstable();
            normalized.dedup();
            if normalized.is_empty() || normalized.iter().any(|d| !(1..=7).contains(d)) {
                return Err(AppError::bad_request(
                    "INVALID_WORKING_DAYS",
                    "Hari kerja harus berisi minimal 1 hari valid (1 = Senin s.d. 7 = Minggu).",
                ));
            }
            normalized
        }
        None => existing.working_days.clone(),
    };

    let before = json!({
        "check_in_start": existing.check_in_start.to_string(),
        "check_in_deadline": existing.check_in_deadline.to_string(),
        "check_out_start": existing.check_out_start.to_string(),
        "timezone": existing.timezone,
        "working_days": existing.working_days,
    });

    let mut active: school_settings::ActiveModel = existing.into();
    active.check_in_start = Set(payload.check_in_start);
    active.check_in_deadline = Set(payload.check_in_deadline);
    active.check_out_start = Set(payload.check_out_start);
    active.timezone = Set(tz_str.to_string());
    active.working_days = Set(working_days);
    active.updated_by = Set(Some(user.id));
    active.updated_at = Set(Utc::now().fixed_offset());

    let updated = active.update(&txn).await?;

    let after = json!({
        "check_in_start": updated.check_in_start.to_string(),
        "check_in_deadline": updated.check_in_deadline.to_string(),
        "check_out_start": updated.check_out_start.to_string(),
        "timezone": updated.timezone,
        "working_days": updated.working_days,
    });

    write_audit_log(
        &txn,
        Some(user.id),
        "UPDATE_SCHEDULE",
        Some("school_settings"),
        None,
        json!({ "before": before, "after": after }),
    )
    .await?;

    txn.commit().await?;

    Ok(Json(SchoolSettingsResponse::from_model(
        updated,
        state.config.operator_can_toggle_geofence,
    )))
}
