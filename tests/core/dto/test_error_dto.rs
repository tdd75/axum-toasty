use axum::{http::StatusCode, response::IntoResponse};
use axum_toasty::core::dto::error_dto::ErrorDTO;
use axum_toasty::core::runbook::RunbookError;

#[test]
fn creates_and_formats_error() {
    let error = ErrorDTO::new(StatusCode::BAD_REQUEST, "Test error".to_string());
    assert_eq!(error.status, StatusCode::BAD_REQUEST);
    assert_eq!(error.message, "Test error");
    assert_eq!(format!("{error}"), "<400> Test error");
}

#[test]
fn maps_internal_error() {
    let error = ErrorDTO::map_internal_error("db failed");
    assert_eq!(error.status, StatusCode::INTERNAL_SERVER_ERROR);
    assert!(error.message.contains("db failed"));
}

#[test]
fn converts_into_response() {
    let response = ErrorDTO::new(StatusCode::NOT_FOUND, "Missing".to_string()).into_response();
    assert_eq!(response.status(), StatusCode::NOT_FOUND);
}

#[test]
fn converts_from_runbook_error() {
    let error = ErrorDTO::from(RunbookError::bad_request("invalid args"));
    assert_eq!(error.status, StatusCode::BAD_REQUEST);
    assert_eq!(error.message, "invalid args");
}
