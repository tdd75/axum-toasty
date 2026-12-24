use axum::http::StatusCode;
use uuid::Uuid;

use crate::{
    constant::UploadKind,
    core::{
        context::Context,
        dto::{error_dto::ErrorDTO, response_dto::ResponseDTO},
    },
    dto::file_dto::{FileDTO, FileUpdateDTO},
    repository::upload_repository,
    service::{folder_service, upload_service},
};

/// Renames a file.
pub async fn execute(
    context: &Context,
    id: Uuid,
    dto: FileUpdateDTO,
) -> Result<ResponseDTO<FileDTO>, ErrorDTO> {
    let upload = upload_service::find_attached(context, id, UploadKind::File).await?;
    let name = folder_service::validate_name(context, &dto.name)?;
    let upload = upload_repository::update_name(context, upload, name)
        .await
        .map_err(ErrorDTO::map_internal_error)?;
    Ok(ResponseDTO::new(
        StatusCode::OK,
        upload_service::file_dto(context, upload).await?,
    ))
}
