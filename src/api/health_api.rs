use axum::Extension;
#[allow(unused_imports)]
use axum::http::StatusCode;

use crate::{
    core::{
        context::Context,
        dto::{error_dto::ErrorDTO, response_dto::ResponseDTO},
    },
    dto::health_dto::HealthDTO,
    use_case::health::check_health_use_case,
};

#[utoipa::path(
    get,
    path = "/api/v1/health/",
    tags = ["Health"],
    responses((status = StatusCode::OK, body = HealthDTO)),
)]
pub async fn check_health(
    Extension(context): Extension<Context>,
) -> Result<ResponseDTO<HealthDTO>, ErrorDTO> {
    check_health_use_case::execute(&context).await
}
