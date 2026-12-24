use axum::http::StatusCode;
use uuid::Uuid;

use crate::{
    core::{
        context::Context,
        dto::{error_dto::ErrorDTO, response_dto::ResponseDTO},
    },
    dto::folder_dto::FolderDTO,
    repository::folder_repository,
    service::folder_service,
};

pub async fn execute(context: &Context, id: Uuid) -> Result<ResponseDTO<FolderDTO>, ErrorDTO> {
    let folder = folder_service::find_owned(context, id).await?;
    let folders = folder_repository::find_by_user(context, folder.user_id)
        .await
        .map_err(ErrorDTO::map_internal_error)?;
    let path = folder_service::path(&folders, folder.id);
    Ok(ResponseDTO::new(
        StatusCode::OK,
        FolderDTO {
            path: Some(path),
            ..folder.into()
        },
    ))
}
