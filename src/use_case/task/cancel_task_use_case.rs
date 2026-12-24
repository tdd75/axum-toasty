use axum::http::StatusCode;
use rust_i18n::t;
use uuid::Uuid;

use crate::{
    config::setting::Setting,
    core::{
        r#async::progress::{TaskProgress, TaskStatus},
        broadcast::websocket::BroadcastMessage,
        caching::{get_cached_task_status, request_task_cancel},
        context::Context,
        dto::{error_dto::ErrorDTO, response_dto::ResponseDTO},
    },
};

/// Asks one of the user's running tasks to stop; it finishes the current file first.
pub async fn execute(
    context: &Context,
    user_id: Uuid,
    task_id: &str,
) -> Result<ResponseDTO<()>, ErrorDTO> {
    let redis_url = Setting::new().redis_url;
    let unavailable = |error: eyre::Report| {
        tracing::warn!("Could not cancel task {task_id}: {error}");
        ErrorDTO::new(
            StatusCode::SERVICE_UNAVAILABLE,
            t!("task.queue_unavailable", locale = &context.locale).to_string(),
        )
    };
    let running = get_cached_task_status::<BroadcastMessage>(&redis_url, task_id)
        .await
        .map_err(unavailable)?
        .and_then(|message| serde_json::from_value::<TaskProgress>(message.data).ok())
        .is_some_and(|progress| {
            progress.user_id == user_id && progress.status == TaskStatus::Running
        });
    if !running {
        return Err(ErrorDTO::new(
            StatusCode::NOT_FOUND,
            t!("task.not_running", locale = &context.locale).to_string(),
        ));
    }
    request_task_cancel(&redis_url, task_id)
        .await
        .map_err(unavailable)?;
    Ok(ResponseDTO::new(StatusCode::NO_CONTENT, ()))
}
