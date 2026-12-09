use axum::{extract::State, Json};
use chrono::Utc;
use sea_orm::{ActiveModelTrait, Set, TransactionTrait};
use serde_json::json;

use crate::db::entities::school_settings;
use crate::db::entities::sea_orm_active_enums::UserRole;
use crate::features::school_settings::dto::{SchoolSettingsResponse, UpdateGeofenceRequest};
use crate::features::school_settings::get_settings::load_school_settings;
use crate::shared::audit::write_audit_log;
use crate::shared::auth::CurrentUser;
use crate::shared::error::{AppError, AppResult};
use crate::shared::state::AppState;

pub async fn update_geofence(
    State(state): State<AppState>,
    user: CurrentUser,
    Json(payload): Json<UpdateGeofenceRequest>,
) -> AppResult<Json<SchoolSettingsResponse>> {
    match user.role {
        UserRole::Admin => {}
        UserRole::Operator if state.config.operator_can_toggle_geofence => {}
        _ => {
            return Err(AppError::forbidden(
                "FORBIDDEN",
                "Anda tidak memiliki hak akses mengubah konfigurasi geofence.",
            ));
        }
    }

    if !(-90.0..=90.0).contains(&payload.latitude) || !(-180.0..=180.0).contains(&payload.longitude) {
        return Err(AppError::bad_request(
            "INVALID_COORDINATES",
            "Koordinat latitude/longitude tidak valid.",
        ));
    }

    if payload.radius_meters <= 0 || payload.radius_meters > 10_000 {
        return Err(AppError::bad_request(
            "INVALID_RADIUS",
            "Radius geofence harus antara 1 hingga 10.000 meter.",
        ));
    }

    let txn = state.db.begin().await?;
    let existing = load_school_settings(&txn).await?;

    let before = json!({
        "latitude": existing.latitude,
        "longitude": existing.longitude,
        "radius_meters": existing.radius_meters,
        "geofence_enabled": existing.geofence_enabled,
    });

    let mut active: school_settings::ActiveModel = existing.into();
    active.latitude = Set(payload.latitude);
    active.longitude = Set(payload.longitude);
    active.radius_meters = Set(payload.radius_meters);
    active.geofence_enabled = Set(payload.geofence_enabled);
    active.updated_by = Set(Some(user.id));
    active.updated_at = Set(Utc::now().fixed_offset());

    let updated = active.update(&txn).await?;

    let after = json!({
        "latitude": updated.latitude,
        "longitude": updated.longitude,
        "radius_meters": updated.radius_meters,
        "geofence_enabled": updated.geofence_enabled,
    });

    write_audit_log(
        &txn,
        Some(user.id),
        "UPDATE_GEOFENCE",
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
