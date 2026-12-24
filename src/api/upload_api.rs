#[allow(unused_imports)]
use axum::http::StatusCode;
use axum::{Extension, Json, extract::Path};
use uuid::Uuid;

use crate::{
    core::{
        context::Context,
        dto::{error_dto::ErrorDTO, response_dto::ResponseDTO},
    },
    dto::upload_dto::{PresignUploadDTO, PresignedUploadDTO},
    model::user::User,
    use_case::upload::{cancel_upload_use_case, presign_upload_use_case},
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

#[utoipa::path(
    delete,
    path = "/api/v1/upload/{id}/",
    tags = ["Upload"],
    security(("bearer_auth" = [])),
    params(("id" = Uuid, Path)),
    responses((status = StatusCode::NO_CONTENT)),
)]
pub async fn cancel_upload(
    Extension(current_user): Extension<User>,
    Extension(context): Extension<Context>,
    Path(id): Path<Uuid>,
) -> Result<ResponseDTO<()>, ErrorDTO> {
    cancel_upload_use_case::execute(&context, current_user.id, id).await
}
