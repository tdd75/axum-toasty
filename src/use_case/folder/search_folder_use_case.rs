use axum::http::StatusCode;

use crate::{
    core::{
        context::Context,
        dto::{error_dto::ErrorDTO, response_dto::ResponseDTO},
    },
    dto::folder_dto::{FolderDTO, FolderListDTO, FolderSearchParamsDTO},
    repository::folder_repository,
    service::folder_service,
};

pub async fn execute(
    context: &Context,
    user_id: i32,
    dto: FolderSearchParamsDTO,
) -> Result<ResponseDTO<FolderListDTO>, ErrorDTO> {
    let folders = folder_repository::find_by_user(context, user_id)
        .await
        .map_err(ErrorDTO::map_internal_error)?;
    let name = dto
        .name
        .as_deref()
        .map(|name| name.trim().to_lowercase())
        .filter(|name| !name.is_empty());
    if name.is_none() {
        folder_service::ensure_target(context, dto.parent_id).await?;
    }

    let items = folders
        .into_iter()
        .filter(|folder| match &name {
            Some(name) => folder.name.to_lowercase().contains(name),
            None => folder.parent_id == dto.parent_id,
        })
        .map(FolderDTO::from)
        .collect();
    Ok(ResponseDTO::new(StatusCode::OK, FolderListDTO { items }))
}
