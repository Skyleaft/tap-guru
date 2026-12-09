pub mod dto;
pub mod list;
pub mod review;
pub mod submit;

use axum::{
    routing::{get, patch, post},
    Router,
};

use crate::shared::state::AppState;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/mobile/leaves", post(submit::submit_leave).get(list::list_mobile_leaves))
        .route("/web/leaves", get(list::list_web_leaves))
        .route("/web/leaves/{id}/review", patch(review::review_leave))
}
