pub mod config;
pub mod db;
pub mod features;
pub mod shared;

use axum::{
    extract::{DefaultBodyLimit, State},
    http::{header, Method},
    routing::get,
    Json, Router,
};
use serde_json::{json, Value};
use tower_http::{
    compression::CompressionLayer,
    cors::CorsLayer,
    trace::TraceLayer,
};

use crate::shared::error::AppError;
use crate::shared::proxy::proxy_to_frontend;
use crate::shared::state::AppState;

async fn health(State(state): State<AppState>) -> Result<Json<Value>, AppError> {
    state.db.ping().await?;
    Ok(Json(json!({
        "status": "ok",
        "service": "tapguru-backend",
        "database": "connected"
    })))
}

pub fn build_app_router(state: AppState) -> Router {
    let api_router = Router::new()
        .route("/health", get(health))
        .merge(features::auth::router())
        .merge(features::attendance::router())
        .merge(features::leaves::router())
        .merge(features::monitoring::router())
        .merge(features::recap::router())
        .merge(features::users::router())
        .merge(features::notifications::router())
        .merge(features::school_settings::router());

    let cors = CorsLayer::new()
        .allow_methods([
            Method::GET,
            Method::POST,
            Method::PUT,
            Method::PATCH,
            Method::DELETE,
            Method::OPTIONS,
        ])
        .allow_headers([
            header::AUTHORIZATION,
            header::CONTENT_TYPE,
            header::ACCEPT,
        ])
        .allow_origin(tower_http::cors::Any);

    Router::new()
        .nest("/api/v1", api_router)
        .fallback(proxy_to_frontend)
        .layer(DefaultBodyLimit::max(8 * 1024 * 1024))
        .layer(CompressionLayer::new())
        .layer(TraceLayer::new_for_http())
        .layer(cors)
        .with_state(state)
}
