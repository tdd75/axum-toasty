use crate::{config::setting::Setting, core::r#async::progress::mark_task_queued};
use axum::http::StatusCode;
use rust_i18n::t;
use uuid::Uuid;

use crate::{
    config::setting::MessageType,
    core::{
        r#async::{TaskType, publish_task},
        context::Context,
        dto::{error_dto::ErrorDTO, response_dto::ResponseDTO},
    },
    dto::drive_dto::{DriveTransferDTO, DriveTransferTaskDTO},
    service::{drive_service, folder_service, upload_service},
};

/// Starts copying a folder between the app and Google Drive; progress streams on `/ws/v1/task/{task_id}/`.
pub async fn execute(
    context: &Context,
    user_id: Uuid,
    dto: DriveTransferDTO,
) -> Result<ResponseDTO<DriveTransferTaskDTO>, ErrorDTO> {
    drive_service::require_credentials(context)?;
    drive_service::find_account(context, user_id).await?;
    upload_service::storage(context)?;
    if let Some(folder_id) = dto.folder_id {
        folder_service::find_owned(context, folder_id).await?;
    }
    let producer = context.producer.as_ref().ok_or_else(|| {
        ErrorDTO::new(
            StatusCode::SERVICE_UNAVAILABLE,
            t!("task.queue_unavailable", locale = &context.locale).to_string(),
        )
    })?;

    let task_id = Uuid::new_v4().to_string();
    mark_task_queued(&Setting::new().redis_url, &task_id).await;
    publish_task(
        producer.as_ref().as_ref(),
        TaskType::TransferDrive {
            task_id: task_id.clone(),
            user_id,
            locale: context.locale.clone(),
            direction: dto.direction,
            drive_folder_id: dto.drive_folder_id,
            folder_id: dto.folder_id,
        },
        Some(MessageType::Tasks.as_ref()),
    )
    .await
    .map_err(ErrorDTO::map_internal_error)?;
    Ok(ResponseDTO::new(
        StatusCode::ACCEPTED,
        DriveTransferTaskDTO { task_id },
    ))
}
