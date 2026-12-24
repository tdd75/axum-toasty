use std::collections::HashMap;
use uuid::Uuid;

use axum::http::StatusCode;

use crate::util::text::nfc;
use crate::{
    constant::UploadKind,
    core::{
        context::Context,
        dto::{error_dto::ErrorDTO, response_dto::ResponseDTO},
    },
    dto::folder_dto::{FolderDTO, FolderListDTO, FolderSearchParamsDTO},
    repository::{folder_repository, upload_repository},
    service::folder_service,
};

pub async fn execute(
    context: &Context,
    user_id: Uuid,
    dto: FolderSearchParamsDTO,
) -> Result<ResponseDTO<FolderListDTO>, ErrorDTO> {
    let folders = folder_repository::find_by_user(context, user_id)
        .await
        .map_err(ErrorDTO::map_internal_error)?;
    let name = dto
        .name
        .as_deref()
        .map(|name| nfc(name.trim()).to_lowercase())
        .filter(|name| !name.is_empty());
    if name.is_none() {
        folder_service::ensure_target(context, dto.parent_id).await?;
    }

    let listed: Vec<_> = folders
        .iter()
        .filter(|folder| match &name {
            Some(name) => folder.name.to_lowercase().contains(name),
            None => folder.parent_id == dto.parent_id,
        })
        .cloned()
        .collect();
    let ids: Vec<Uuid> = listed.iter().map(|folder| folder.id).collect();
    let files = upload_repository::find_attached_in_folders(
        context,
        user_id,
        UploadKind::File.as_ref(),
        &folder_service::with_descendants(&folders, &ids),
    )
    .await
    .map_err(ErrorDTO::map_internal_error)?;
    let mut direct: HashMap<Uuid, u64> = HashMap::new();
    for file in &files {
        if let Some(folder_id) = file.folder_id {
            *direct.entry(folder_id).or_default() += file.size.max(0) as u64;
        }
    }

    let items = listed
        .into_iter()
        .map(|folder| {
            let size = folder_service::with_descendants(&folders, &[folder.id])
                .iter()
                .filter_map(|id| direct.get(id))
                .sum();
            FolderDTO {
                size: Some(size),
                ..FolderDTO::from(folder)
            }
        })
        .collect();
    Ok(ResponseDTO::new(StatusCode::OK, FolderListDTO { items }))
}
