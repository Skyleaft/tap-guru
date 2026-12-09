use axum::{extract::State, Json};
use sea_orm::{ConnectionTrait, EntityTrait};

use crate::db::entities::school_settings;
use crate::db::entities::sea_orm_active_enums::UserRole;
use crate::features::school_settings::dto::SchoolSettingsResponse;
use crate::shared::auth::CurrentUser;
use crate::shared::error::{AppError, AppResult};
use crate::shared::state::AppState;

pub async fn load_school_settings<C: ConnectionTrait>(db: &C) -> AppResult<school_settings::Model> {
    school_settings::Entity::find_by_id(1_i16)
        .one(db)
        .await?
        .ok_or_else(|| {
            AppError::Internal("Konfigurasi school_settings (id=1) belum diinisialisasi.".to_string())
        })
}

pub async fn get_settings(
    State(state): State<AppState>,
    user: CurrentUser,
) -> AppResult<Json<SchoolSettingsResponse>> {
    user.require_roles(&[UserRole::Operator, UserRole::KepalaSekolah, UserRole::Admin])?;
    let model = load_school_settings(&state.db).await?;
    Ok(Json(SchoolSettingsResponse::from_model(
        model,
        state.config.operator_can_toggle_geofence,
    )))
}
