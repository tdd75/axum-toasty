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
    dto::file_dto::{CoverScope, FileCoverFindDTO, FileCoverFindTaskDTO},
    service::upload_service,
};

/// Starts finding covers for the user's songs; progress streams on `/ws/v1/task/{task_id}/`.
pub async fn execute(
    context: &Context,
    user_id: i32,
    dto: FileCoverFindDTO,
) -> Result<ResponseDTO<FileCoverFindTaskDTO>, ErrorDTO> {
    if dto.scope == CoverScope::Selected && dto.file_ids.is_empty() {
        return Err(ErrorDTO::new(
            StatusCode::BAD_REQUEST,
            t!("file.cover.find.empty", locale = &context.locale).to_string(),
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
    mark_task_queued(&Setting::new().redis_url, &task_id).await;
    publish_task(
        producer.as_ref().as_ref(),
        TaskType::FindCovers {
            task_id: task_id.clone(),
            user_id,
            locale: context.locale.clone(),
            scope: dto.scope,
            file_ids: dto.file_ids,
        },
        Some(MessageType::Tasks.as_ref()),
    )
    .await
    .map_err(ErrorDTO::map_internal_error)?;
    Ok(ResponseDTO::new(
        StatusCode::ACCEPTED,
        FileCoverFindTaskDTO { task_id },
    ))
}
