use axum::{
    http::{HeaderMap, HeaderValue, StatusCode},
    response::IntoResponse,
};
use axum_toasty::core::dto::response_dto::ResponseDTO;
use serde::Serialize;

#[derive(Debug, Serialize, PartialEq)]
struct TestData {
    id: u32,
    name: &'static str,
}

#[test]
fn creates_response_dto() {
    let response = ResponseDTO::new(
        StatusCode::OK,
        TestData {
            id: 1,
            name: "test",
        },
    );

    assert_eq!(response.status, StatusCode::OK);
    assert_eq!(response.data.id, 1);
}

#[test]
fn includes_headers_when_present() {
    let mut headers = HeaderMap::new();
    headers.insert("x-test", HeaderValue::from_static("ok"));

    let response = ResponseDTO::with_headers(StatusCode::CREATED, "done", headers);
    let response = response.into_response();

    assert_eq!(response.status(), StatusCode::CREATED);
    assert_eq!(response.headers()["x-test"], "ok");
}
