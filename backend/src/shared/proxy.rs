use axum::{
    body::Body,
    extract::{Request, State},
    http::{header, StatusCode},
    response::Response,
};
use http_body_util::BodyExt;

use crate::shared::state::AppState;

/// Internal reverse proxy forwarding non-API requests (`/*`) to the Bun SvelteKit SSR server.
pub async fn proxy_to_frontend(
    State(state): State<AppState>,
    req: Request<Body>,
) -> Response {
    let path_and_query = req
        .uri()
        .path_and_query()
        .map(|pq| pq.as_str())
        .unwrap_or("/");
    let target_url = format!(
        "{}{}",
        state.config.fe_internal_url.trim_end_matches('/'),
        path_and_query
    );

    let method = req.method().clone();
    let headers = req.headers().clone();
    let body_bytes = match req.into_body().collect().await {
        Ok(collected) => collected.to_bytes(),
        Err(_) => return Response::builder().status(StatusCode::BAD_REQUEST).body(Body::empty()).unwrap(),
    };

    let mut out_req = state.http.request(method, &target_url);
    for (name, value) in headers.iter() {
        if name == header::HOST || name == header::CONNECTION {
            continue;
        }
        out_req = out_req.header(name, value);
    }

    if !body_bytes.is_empty() {
        out_req = out_req.body(body_bytes);
    }

    match out_req.send().await {
        Ok(upstream) => {
            let status = upstream.status();
            let mut builder = Response::builder().status(status);
            for (name, value) in upstream.headers().iter() {
                if name == header::TRANSFER_ENCODING || name == header::CONNECTION {
                    continue;
                }
                builder = builder.header(name, value);
            }
            let bytes = upstream.bytes().await.unwrap_or_default();
            builder.body(Body::from(bytes)).unwrap_or_else(|_| {
                Response::builder()
                    .status(StatusCode::BAD_GATEWAY)
                    .body(Body::empty())
                    .unwrap()
            })
        }
        Err(err) => {
            tracing::warn!(target_url = %target_url, error = %err, "Frontend SSR proxy unavailable");
            Response::builder()
                .status(StatusCode::BAD_GATEWAY)
                .header(header::CONTENT_TYPE, "text/plain; charset=utf-8")
                .body(Body::from("Frontend SSR service is starting or unavailable."))
                .unwrap()
        }
    }
}
