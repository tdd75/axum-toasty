use axum::http::StatusCode;

use crate::{
    constant::{ROLE_ADMIN, UploadKind},
    core::{
        context::Context,
        dto::{error_dto::ErrorDTO, response_dto::ResponseDTO},
    },
    dto::admin_dto::AdminStatsDTO,
    repository::{upload_repository, user_repository},
};

pub async fn execute(context: &Context) -> Result<ResponseDTO<AdminStatsDTO>, ErrorDTO> {
    let user_count = user_repository::count(context, None)
        .await
        .map_err(ErrorDTO::map_internal_error)?;
    let admin_count = user_repository::count(context, Some(ROLE_ADMIN))
        .await
        .map_err(ErrorDTO::map_internal_error)?;
    let usage = upload_repository::total_usage(context, UploadKind::File.as_ref())
        .await
        .map_err(ErrorDTO::map_internal_error)?;

    Ok(ResponseDTO::new(
        StatusCode::OK,
        AdminStatsDTO {
            user_count,
            admin_count,
            file_count: usage.file_count,
            used_bytes: usage.used_bytes,
            shared_count: usage.shared_count,
        },
    ))
}
