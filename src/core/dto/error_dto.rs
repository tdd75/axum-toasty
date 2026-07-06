use axum::Json;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use serde::Serialize;
use serde_json::json;

use utoipa::ToSchema;

use rust_i18n::t;

use crate::core::dto::util::{ToJson, serialize_status_code};
use crate::core::runbook::RunbookError;

#[derive(Debug, Serialize, ToSchema)]
pub struct ErrorDTO {
    #[schema(value_type = u64)]
    #[serde(serialize_with = "serialize_status_code")]
    pub status: StatusCode,
    pub message: String,
}

impl ErrorDTO {
    pub fn new(status: StatusCode, message: String) -> Self {
        Self { status, message }
    }

    pub fn map_internal_error(e: impl std::fmt::Display) -> Self {
        let report = eyre::eyre!("{}", e);
        tracing::error!(error = ?report, "Internal error mapped to response");

        Self::new(
            StatusCode::INTERNAL_SERVER_ERROR,
            t!("common.internal_server_error", error = e, locale = "en").to_string(),
        )
    }
}

impl IntoResponse for ErrorDTO {
    fn into_response(self) -> Response {
        let status = self.status;
        let body = Json(json!({
            "message": self.message,
        }));
        (status, body).into_response()
    }
}

impl std::error::Error for ErrorDTO {}

impl std::fmt::Display for ErrorDTO {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "<{}> {}", self.status.as_u16(), self.message)
    }
}

impl From<eyre::Report> for ErrorDTO {
    fn from(err: eyre::Report) -> Self {
        Self::map_internal_error(err)
    }
}

impl From<RunbookError> for ErrorDTO {
    fn from(err: RunbookError) -> Self {
        Self::new(err.status, err.message)
    }
}

impl ToJson for ErrorDTO {}
