use std::collections::HashSet;
use uuid::Uuid;

use axum::http::StatusCode;

use crate::{
    config::setting::MessageType,
    constant::UploadKind,
    core::{
        r#async::{TaskType, publish_task},
        context::Context,
        dto::{error_dto::ErrorDTO, response_dto::ResponseDTO},
    },
    dto::file_dto::{FileConflictPolicy, FileCreateDTO, FileDTO},
    model::upload::Upload,
    repository::upload_repository,
    service::{folder_service, upload_service},
    util::media::{storyboard, thumbnail},
};

pub async fn execute(
    context: &Context,
    dto: FileCreateDTO,
) -> Result<ResponseDTO<FileDTO>, ErrorDTO> {
    folder_service::ensure_target(context, dto.folder_id).await?;
    let upload = upload_service::attach(context, dto.upload_id, UploadKind::File).await?;
    let upload = match dto.folder_id {
        Some(folder_id) => upload_repository::update_folder(context, upload, Some(folder_id))
            .await
            .map_err(ErrorDTO::map_internal_error)?,
        None => upload,
    };
    let upload = match dto.on_conflict {
        Some(policy) => resolve_conflict(context, upload, policy).await?,
        None => upload,
    };
    if thumbnail::supports(&upload.content_type, upload.name.as_deref())
        || storyboard::supports(&upload.content_type)
    {
        queue_thumbnail(context, upload.id).await;
    }

    Ok(ResponseDTO::new(
        StatusCode::CREATED,
        upload_service::file_dto(context, upload).await?,
    ))
}

async fn resolve_conflict(
    context: &Context,
    upload: Upload,
    policy: FileConflictPolicy,
) -> Result<Upload, ErrorDTO> {
    let name = upload.name.clone().unwrap_or_default();
    let siblings: Vec<Upload> = upload_repository::find_attached_in_folder(
        context,
        upload.user_id,
        UploadKind::File.as_ref(),
        upload.folder_id,
    )
    .await
    .map_err(ErrorDTO::map_internal_error)?
    .into_iter()
    .filter(|sibling| sibling.id != upload.id)
    .collect();

    match policy {
        FileConflictPolicy::Replace => {
            let same: Vec<Upload> = siblings
                .into_iter()
                .filter(|sibling| sibling.name.as_deref() == Some(name.as_str()))
                .collect();
            upload_service::delete_files(context, same).await?;
            Ok(upload)
        }
        FileConflictPolicy::KeepBoth => {
            let taken: HashSet<String> = siblings
                .into_iter()
                .filter_map(|sibling| sibling.name)
                .collect();
            let unique = upload_service::unique_name(&name, &taken);
            if unique == name {
                return Ok(upload);
            }
            upload_repository::update_name(context, upload, unique)
                .await
                .map_err(ErrorDTO::map_internal_error)
        }
    }
}

// Thumbnails are optional, so a missing queue only skips them.
async fn queue_thumbnail(context: &Context, upload_id: Uuid) {
    let Some(producer) = context.producer.as_ref() else {
        return;
    };
    if let Err(error) = publish_task(
        producer.as_ref().as_ref(),
        TaskType::GenerateThumbnail { upload_id },
        Some(MessageType::Tasks.as_ref()),
    )
    .await
    {
        tracing::warn!(
            "Failed to queue thumbnail for upload {}: {}",
            upload_id,
            error
        );
    }
}
