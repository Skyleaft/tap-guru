pub mod config;
pub mod db;
pub mod features;
pub mod shared;

use axum::{
    extract::{DefaultBodyLimit, State},
    http::{header, Method},
    middleware,
    routing::get,
    Json, Router,
};
use serde_json::{json, Value};
use tower_http::{
    compression::CompressionLayer,
    cors::CorsLayer,
};

use crate::shared::error::AppError;
use crate::shared::logging::request_logging_middleware;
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
        .layer(middleware::from_fn(request_logging_middleware))
        .layer(cors)
        .with_state(state)
}
