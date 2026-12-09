pub mod dto;
pub mod google_sso;
pub mod jwks;
pub mod local_auth;

use axum::Router;

use crate::shared::state::AppState;

pub fn router() -> Router<AppState> {
    local_auth::router()
}
