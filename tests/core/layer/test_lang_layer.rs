use axum::http::{HeaderMap, HeaderValue, Request, StatusCode};
use axum::{Router, middleware, routing::get};
use tower::ServiceExt;

use axum_toasty::core::layer::lang_layer::{
    RequestLocale, get_accept_language, get_locale_from_query_params, get_request_locale,
    lang_middleware,
};

#[test]
fn extracts_accept_language_header() {
    let mut headers = HeaderMap::new();
    headers.insert(
        "Accept-Language",
        HeaderValue::from_static("vi-VN,vi;q=0.9"),
    );

    let lang = get_accept_language(&headers).unwrap();
    assert_eq!(lang.as_deref(), Some("vi-VN,vi;q=0.9"));
}

#[test]
fn rejects_invalid_accept_language_header() {
    let mut headers = HeaderMap::new();
    headers.insert(
        "Accept-Language",
        HeaderValue::from_bytes(&[0xFF, 0xFE]).unwrap(),
    );

    let error = get_accept_language(&headers).unwrap_err();
    assert_eq!(error.status, StatusCode::BAD_REQUEST);
}

#[test]
fn extracts_locale_from_query_param() {
    let locale = get_locale_from_query_params(Some("lang=vi")).unwrap();
    assert_eq!(locale, "vi");
}

#[test]
fn query_param_locale_overrides_accept_language_header() {
    let request = Request::builder()
        .uri("/test?lang=vi")
        .header("Accept-Language", "en-US,en;q=0.9")
        .body(axum::body::Body::empty())
        .unwrap();

    let locale = get_request_locale(&request).unwrap();
    assert_eq!(locale.as_str(), "vi");
}

#[tokio::test]
async fn language_middleware_allows_requests_with_or_without_header() {
    async fn handler(locale: Option<axum::Extension<RequestLocale>>) -> &'static str {
        if let Some(axum::Extension(locale)) = locale {
            let _ = locale.as_str();
        }
        "ok"
    }

    let app = Router::new()
        .route("/test", get(handler))
        .layer(middleware::from_fn(lang_middleware));

    for request in [
        Request::builder()
            .uri("/test")
            .header("Accept-Language", "en-US,en;q=0.9")
            .body(axum::body::Body::empty())
            .unwrap(),
        Request::builder()
            .uri("/test")
            .body(axum::body::Body::empty())
            .unwrap(),
    ] {
        let response = app.clone().oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::OK);
    }
}
