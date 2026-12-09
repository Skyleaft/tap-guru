pub mod sse;
pub mod today;

use axum::{routing::get, Router};

use crate::shared::state::AppState;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/realtime/attendance", get(sse::attendance_sse))
        .route("/web/monitoring/today", get(today::get_monitoring_today))
}
