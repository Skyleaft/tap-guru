pub mod audit_logs;
pub mod dto;
pub mod handlers;

use axum::{
    routing::{get, patch},
    Router,
};

use crate::shared::state::AppState;

pub fn router() -> Router<AppState> {
    Router::new()
        .route(
            "/web/users",
            get(handlers::list_users).post(handlers::create_user),
        )
        .route("/web/users/{id}", patch(handlers::update_user))
        .route("/web/audit-logs", get(audit_logs::list_audit_logs))
}
