use axum::http::StatusCode;
use rust_i18n::t;
use uuid::Uuid;

use crate::{
    constant::UploadKind,
    core::{
        context::Context,
        dto::{error_dto::ErrorDTO, response_dto::ResponseDTO},
    },
    dto::file_dto::FileMoveDTO,
    repository::{folder_repository, upload_repository},
    service::folder_service,
};

/// Moves files and folders into another folder, or to the top level.
pub async fn execute(
    context: &Context,
    user_id: Uuid,
    dto: FileMoveDTO,
) -> Result<ResponseDTO<()>, ErrorDTO> {
    folder_service::ensure_target(context, dto.target_id).await?;

    let uploads = upload_repository::find_attached_by_ids(
        context,
        user_id,
        UploadKind::File.as_ref(),
        &dto.file_ids,
    )
    .await
    .map_err(ErrorDTO::map_internal_error)?;
    let folders = folder_repository::find_by_user(context, user_id)
        .await
        .map_err(ErrorDTO::map_internal_error)?;
    let moving: Vec<_> = folders
        .iter()
        .filter(|folder| dto.folder_ids.contains(&folder.id))
        .cloned()
        .collect();
    if uploads.len() != dto.file_ids.len() || moving.len() != dto.folder_ids.len() {
        return Err(ErrorDTO::new(
            StatusCode::NOT_FOUND,
            t!("file.not_found", locale = &context.locale).to_string(),
        ));
    }
    if let Some(target) = dto.target_id
        && folder_service::with_descendants(&folders, &dto.folder_ids).contains(&target)
    {
        return Err(ErrorDTO::new(
            StatusCode::BAD_REQUEST,
            t!("folder.move_into_itself", locale = &context.locale).to_string(),
        ));
    }

    for upload in uploads {
        upload_repository::update_folder(context, upload, dto.target_id)
            .await
            .map_err(ErrorDTO::map_internal_error)?;
    }
    for folder in moving {
        folder_repository::update_parent(context, folder, dto.target_id)
            .await
            .map_err(ErrorDTO::map_internal_error)?;
    }
    Ok(ResponseDTO::new(StatusCode::NO_CONTENT, ()))
}
