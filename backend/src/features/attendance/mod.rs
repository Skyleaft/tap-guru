pub mod check_in;
pub mod check_out;
pub mod dto;
pub mod logs;
pub mod validation;

use axum::{
    routing::{get, post},
    Router,
};

use crate::shared::state::AppState;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/mobile/attendance/today", get(logs::get_today))
        .route("/mobile/attendance/check-in", post(check_in::check_in))
        .route("/mobile/attendance/check-out", post(check_out::check_out))
        .route("/mobile/attendance/logs", get(logs::get_monthly_logs))
}
