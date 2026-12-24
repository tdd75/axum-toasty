use axum::http::StatusCode;
use uuid::Uuid;

use crate::{
    core::{
        context::Context,
        dto::{error_dto::ErrorDTO, response_dto::ResponseDTO},
    },
    dto::folder_dto::{FolderCreateDTO, FolderDTO},
    model::folder::Folder,
    repository::folder_repository,
    service::folder_service,
};

pub async fn execute(
    context: &Context,
    user_id: Uuid,
    dto: FolderCreateDTO,
) -> Result<ResponseDTO<FolderDTO>, ErrorDTO> {
    let name = folder_service::validate_name(context, &dto.name)?;
    folder_service::ensure_target(context, dto.parent_id).await?;
    let folder = folder_repository::create(
        context,
        Folder {
            user_id,
            parent_id: dto.parent_id,
            name,
            ..Default::default()
        },
    )
    .await
    .map_err(ErrorDTO::map_internal_error)?;
    Ok(ResponseDTO::new(StatusCode::CREATED, folder.into()))
}
