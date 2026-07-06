use axum::http::StatusCode;

use crate::{
    core::{
        context::Context,
        dto::{error_dto::ErrorDTO, response_dto::ResponseDTO},
    },
    dto::health_dto::HealthDTO,
};

/// Reaching this point means the request got a database transaction, so the app can serve traffic.
pub async fn execute(_context: &Context) -> Result<ResponseDTO<HealthDTO>, ErrorDTO> {
    Ok(ResponseDTO::new(
        StatusCode::OK,
        HealthDTO {
            status: "ok".to_string(),
        },
    ))
}
