#[allow(unused_imports)]
use axum::http::StatusCode;
use axum::{Extension, Json};

use crate::{
    core::{
        context::Context,
        dto::{error_dto::ErrorDTO, response_dto::ResponseDTO},
    },
    dto::upload_dto::{PresignUploadDTO, PresignedUploadDTO},
    use_case::upload::presign_upload_use_case,
};

#[utoipa::path(
    post,
    path = "/api/v1/upload/presign/",
    tags = ["Upload"],
    security(("bearer_auth" = [])),
    request_body(content = PresignUploadDTO),
    responses((status = StatusCode::OK, body = PresignedUploadDTO)),
)]
pub async fn presign_upload(
    Extension(context): Extension<Context>,
    Json(dto): Json<PresignUploadDTO>,
) -> Result<ResponseDTO<PresignedUploadDTO>, ErrorDTO> {
    presign_upload_use_case::execute(&context, dto).await
}
