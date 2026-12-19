pub mod broadcast;
pub mod dto;
pub mod fcm_sender;
pub mod inbox;

use axum::{
    routing::{delete, get, patch, post},
    Router,
};

use crate::shared::state::AppState;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/mobile/devices/token", post(inbox::register_device_token))
        .route("/mobile/notifications", get(inbox::list_mobile_notifications))
        .route(
            "/mobile/notifications/read-all",
            patch(inbox::mark_all_notifications_read),
        )
        .route(
            "/mobile/notifications/{id}/read",
            patch(inbox::mark_notification_read),
        )
        .route(
            "/web/notifications/broadcast",
            post(broadcast::send_broadcast),
        )
        .route(
            "/web/notifications/history",
            get(broadcast::list_broadcast_history),
        )
        .route(
            "/web/notifications/history/{batch_id}",
            delete(broadcast::delete_broadcast),
        )
}
