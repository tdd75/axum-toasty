use axum::http::StatusCode;

use axum_toasty::core::runbook::{RunbookError, RunbookExecutionResult, list};

#[test]
fn creates_execution_result() {
    let result = RunbookExecutionResult::new("seed", "done");

    assert_eq!(result.name, "seed");
    assert_eq!(result.message, "done");
}

#[test]
fn creates_common_runbook_errors() {
    let bad_request = RunbookError::bad_request("invalid args");
    assert_eq!(bad_request.status, StatusCode::BAD_REQUEST);
    assert_eq!(bad_request.message, "invalid args");

    let not_found = RunbookError::not_found("missing");
    assert_eq!(not_found.status, StatusCode::NOT_FOUND);

    let unavailable = RunbookError::service_unavailable("offline");
    assert_eq!(unavailable.status, StatusCode::SERVICE_UNAVAILABLE);
}

#[test]
fn formats_internal_error() {
    let error = RunbookError::internal_error("db failed");

    assert_eq!(error.status, StatusCode::INTERNAL_SERVER_ERROR);
    assert_eq!(format!("{error}"), "<500> Internal Server Error: db failed");
}

#[test]
fn lists_available_runbooks_with_metadata() {
    let runbooks = list();

    assert!(runbooks.iter().any(|runbook| runbook.name == "seed"));
    assert!(
        runbooks
            .iter()
            .any(|runbook| runbook.name == "delete-refresh-tokens-by-email")
    );
    assert!(runbooks.iter().all(|runbook| {
        !runbook.name.is_empty() && !runbook.description.is_empty() && !runbook.usage.is_empty()
    }));
}
