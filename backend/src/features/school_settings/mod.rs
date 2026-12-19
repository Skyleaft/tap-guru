pub mod dto;
pub mod get_settings;
pub mod holidays;
pub mod mobile_info;
pub mod update_geofence;
pub mod update_school;
pub mod update_schedule;

use axum::{
    routing::{delete, get, post, put},
    Router,
};

use crate::shared::state::AppState;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/mobile/school", get(mobile_info::get_mobile_school))
        .route("/mobile/holidays", get(mobile_info::list_mobile_holidays))
        .route("/mobile/app-version", get(mobile_info::get_mobile_app_version))
        .route("/files/{*key}", get(update_school::serve_stored_file))
        .route("/web/settings", get(get_settings::get_settings))
        .route("/web/settings/school", put(update_school::update_school_profile))
        .route("/web/settings/school/logo", post(update_school::upload_school_logo))
        .route("/web/settings/geofence", put(update_geofence::update_geofence))
        .route("/web/settings/schedule", put(update_schedule::update_schedule))
        .route(
            "/web/holidays",
            get(holidays::list_holidays).post(holidays::create_holiday),
        )
        .route("/web/holidays/{id}", delete(holidays::delete_holiday))
}
