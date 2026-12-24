use crate::{config::setting::Setting, core::r#async::progress::mark_task_queued};
use axum::http::StatusCode;
use chrono::Utc;
use rust_i18n::t;
use uuid::Uuid;

use crate::{
    config::setting::MessageType,
    constant::{CONFIG_EXPORT_QUEUE_MAX, UPLOAD_KIND_EXPORT, UPLOAD_STATUS_EXPORTING, UploadKind},
    core::{
        r#async::{TaskType, publish_task},
        context::Context,
        dto::{error_dto::ErrorDTO, response_dto::ResponseDTO},
    },
    dto::file_dto::{FileExportDTO, FileExportTaskDTO},
    model::upload::Upload,
    repository::{folder_repository, upload_repository},
    service::{folder_service, system_config_service, upload_service},
};

/// Queues a zip of the selected files behind the user's earlier exports; progress streams on `/ws/v1/task/{task_id}/`.
pub async fn execute(
    context: &Context,
    user_id: Uuid,
    dto: FileExportDTO,
) -> Result<ResponseDTO<FileExportTaskDTO>, ErrorDTO> {
    let mut file_ids = dto.ids;
    let mut name = None;
    if !dto.folder_ids.is_empty() {
        let folders = folder_repository::find_by_user(context, user_id)
            .await
            .map_err(ErrorDTO::map_internal_error)?;
        if file_ids.is_empty()
            && let [id] = dto.folder_ids[..]
        {
            name = folders
                .iter()
                .find(|folder| folder.id == id)
                .map(|folder| format!("{}.zip", folder.name));
        }
        let roots: Vec<Uuid> = dto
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
    let unfinished = upload_repository::find_unfinished_exports(
        context,
        user_id,
        UPLOAD_KIND_EXPORT,
        UPLOAD_STATUS_EXPORTING,
        &upload_service::export_running_since(),
    )
    .await
    .map_err(ErrorDTO::map_internal_error)?;
    let queue_max = system_config_service::get(context, CONFIG_EXPORT_QUEUE_MAX)
        .await
        .map_err(ErrorDTO::map_internal_error)?;
    if unfinished.len() as i64 >= queue_max {
        return Err(ErrorDTO::new(
            StatusCode::TOO_MANY_REQUESTS,
            t!(
                "file.export.queue_full",
                locale = &context.locale,
                max = queue_max
            )
            .to_string(),
        ));
    }
    let producer = context.producer.as_ref().ok_or_else(|| {
        ErrorDTO::new(
            StatusCode::SERVICE_UNAVAILABLE,
            t!("task.queue_unavailable", locale = &context.locale).to_string(),
        )
    })?;

    let task_id = Uuid::new_v4().to_string();
    let name = name.unwrap_or_else(|| format!("files-{}.zip", Utc::now().format("%Y%m%dT%H%M%SZ")));
    upload_repository::create(
        context,
        Upload {
            user_id,
            kind: UPLOAD_KIND_EXPORT.to_string(),
            object_key: upload_service::export_object_key(user_id, &task_id),
            name: Some(name.clone()),
            content_type: "application/zip".to_string(),
            status: UPLOAD_STATUS_EXPORTING.to_string(),
            ..Default::default()
        },
    )
    .await
    .map_err(ErrorDTO::map_internal_error)?;
    mark_task_queued(&Setting::new().redis_url, &task_id).await;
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
        FileExportTaskDTO { task_id, name },
    ))
}
