use axum::http::StatusCode;
use uuid::Uuid;

use crate::{
    core::{
        context::Context,
        dto::{error_dto::ErrorDTO, response_dto::ResponseDTO},
    },
    dto::folder_dto::{FolderDTO, FolderUpdateDTO},
    repository::folder_repository,
    service::folder_service,
};

/// Renames a folder.
pub async fn execute(
    context: &Context,
    id: Uuid,
    dto: FolderUpdateDTO,
) -> Result<ResponseDTO<FolderDTO>, ErrorDTO> {
    let folder = folder_service::find_owned(context, id).await?;
    let name = folder_service::validate_name(context, &dto.name)?;
    let folder = folder_repository::update_name(context, folder, name)
        .await
        .map_err(ErrorDTO::map_internal_error)?;
    Ok(ResponseDTO::new(StatusCode::OK, folder.into()))
}
