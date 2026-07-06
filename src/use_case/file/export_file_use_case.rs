use axum::http::StatusCode;
use rust_i18n::t;
use uuid::Uuid;

use crate::{
    config::setting::MessageType,
    constant::UploadKind,
    core::{
        r#async::{TaskType, publish_task},
        context::Context,
        dto::{error_dto::ErrorDTO, response_dto::ResponseDTO},
    },
    dto::file_dto::{FileExportDTO, FileExportTaskDTO},
    repository::{folder_repository, upload_repository},
    service::{folder_service, upload_service},
};

/// Queues a zip of the selected files; progress streams on `/ws/v1/task/{task_id}/`.
pub async fn execute(
    context: &Context,
    user_id: i32,
    dto: FileExportDTO,
) -> Result<ResponseDTO<FileExportTaskDTO>, ErrorDTO> {
    let mut file_ids = dto.ids;
    if !dto.folder_ids.is_empty() {
        let folders = folder_repository::find_by_user(context, user_id)
            .await
            .map_err(ErrorDTO::map_internal_error)?;
        let roots: Vec<i32> = dto
            .folder_ids
            .into_iter()
            .filter(|id| folders.iter().any(|folder| folder.id == *id))
            .collect();
        let inside = upload_repository::find_attached_in_folders(
            context,
            user_id,
            UploadKind::File.as_ref(),
            &folder_service::with_descendants(&folders, &roots),
        )
        .await
        .map_err(ErrorDTO::map_internal_error)?;
        file_ids.extend(inside.into_iter().map(|upload| upload.id));
    }
    if file_ids.is_empty() {
        return Err(ErrorDTO::new(
            StatusCode::BAD_REQUEST,
            t!("file.export.empty", locale = &context.locale).to_string(),
        ));
    }
    upload_service::storage(context)?;
    let producer = context.producer.as_ref().ok_or_else(|| {
        ErrorDTO::new(
            StatusCode::SERVICE_UNAVAILABLE,
            t!("task.queue_unavailable", locale = &context.locale).to_string(),
        )
    })?;

    let task_id = Uuid::new_v4().to_string();
    publish_task(
        producer.as_ref().as_ref(),
        TaskType::ExportFiles {
            task_id: task_id.clone(),
            user_id,
            file_ids,
            locale: context.locale.clone(),
        },
        Some(MessageType::Tasks.as_ref()),
    )
    .await
    .map_err(ErrorDTO::map_internal_error)?;

    Ok(ResponseDTO::new(
        StatusCode::ACCEPTED,
        FileExportTaskDTO { task_id },
    ))
}
