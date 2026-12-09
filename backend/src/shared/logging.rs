use std::net::SocketAddr;
use std::time::Instant;

use axum::{
    body::Body,
    extract::{ConnectInfo, MatchedPath, Request},
    http::{header::HeaderName, HeaderValue},
    middleware::Next,
    response::Response,
};
use tracing::Instrument;
use uuid::Uuid;

pub static X_REQUEST_ID: HeaderName = HeaderName::from_static("x-request-id");

pub async fn request_logging_middleware(req: Request<Body>, next: Next) -> Response {
    let start = Instant::now();
    let method = req.method().clone();
    let path = req.uri().path().to_string();
    let matched_path = req
        .extensions()
        .get::<MatchedPath>()
        .map(|p| p.as_str().to_string())
        .unwrap_or_else(|| path.clone());

    let client_ip = req
        .headers()
        .get("x-forwarded-for")
        .and_then(|v| v.to_str().ok())
        .and_then(|s| s.split(',').next())
        .map(|s| s.trim().to_string())
        .or_else(|| {
            req.extensions()
                .get::<ConnectInfo<SocketAddr>>()
                .map(|c| c.0.ip().to_string())
        })
        .unwrap_or_else(|| "-".to_string());

    let req_id = req
        .headers()
        .get(&X_REQUEST_ID)
        .and_then(|v| v.to_str().ok())
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| Uuid::now_v7().to_string());

    let span = tracing::info_span!(
        "http_request",
        request_id = %req_id,
        %method,
        route = %matched_path,
        client_ip = %client_ip,
    );

    let mut response = next.run(req).instrument(span.clone()).await;

    if let Ok(val) = HeaderValue::from_str(&req_id) {
        response.headers_mut().insert(X_REQUEST_ID.clone(), val);
    }

    let status = response.status();
    let latency_ms = start.elapsed().as_millis() as u64;
    let is_health = path == "/api/v1/health";

    let _entered = span.enter();
    if status.is_server_error() {
        tracing::error!(
            status = status.as_u16(),
            latency_ms,
            path = %path,
            "HTTP request failed"
        );
    } else if status.is_client_error() {
        tracing::warn!(
            status = status.as_u16(),
            latency_ms,
            path = %path,
            "HTTP client error"
        );
    } else if is_health {
        tracing::debug!(
            status = status.as_u16(),
            latency_ms,
            "Healthcheck OK"
        );
    } else {
        tracing::info!(
            status = status.as_u16(),
            latency_ms,
            path = %path,
            "HTTP request completed"
        );
    }

    response
}
