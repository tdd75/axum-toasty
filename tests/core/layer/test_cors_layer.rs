use axum::{Router, routing::get};
use http::header::ACCESS_CONTROL_ALLOW_HEADERS;
use http::{Method, Request, StatusCode};
use tower::ServiceExt;
use tower_http::cors::CorsLayer;

use axum_toasty::core::layer::cors_layer::get_cors_layer;

#[test]
fn builds_a_cors_layer() {
    let layer = get_cors_layer();
    let _: CorsLayer = layer;
}

#[tokio::test]
async fn allows_simple_requests_through_router() {
    async fn handler() -> &'static str {
        "ok"
    }

    let app = Router::new()
        .route("/test", get(handler))
        .layer(get_cors_layer());
    let response = app
        .oneshot(
            Request::builder()
                .uri("/test")
                .header("Origin", "http://localhost:3000")
                .body(axum::body::Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);
}

#[tokio::test]
async fn handles_preflight_requests() {
    async fn handler() -> &'static str {
        "ok"
    }

    let app = Router::new()
        .route("/test", get(handler))
        .layer(get_cors_layer());
    let response = app
        .oneshot(
            Request::builder()
                .method(Method::OPTIONS)
                .uri("/test")
                .header("Origin", "http://localhost:3000")
                .header("Access-Control-Request-Method", "POST")
                .header(
                    "Access-Control-Request-Headers",
                    "content-type,accept-language",
                )
                .body(axum::body::Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert!(response.status() == StatusCode::OK || response.status() == StatusCode::NO_CONTENT);
    let allow_headers = response
        .headers()
        .get(ACCESS_CONTROL_ALLOW_HEADERS)
        .and_then(|value| value.to_str().ok())
        .unwrap_or_default()
        .to_ascii_lowercase();
    assert!(allow_headers.contains("accept-language"));
}
