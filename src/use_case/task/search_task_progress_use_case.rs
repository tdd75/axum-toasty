use axum::http::StatusCode;

use crate::{
    config::setting::Setting,
    constant::TASK_STATUS_LOOKUP_MAX,
    core::{
        r#async::progress::TaskProgress,
        broadcast::websocket::BroadcastMessage,
        caching::get_cached_task_statuses,
        dto::{error_dto::ErrorDTO, response_dto::ResponseDTO},
    },
    dto::task_dto::{TaskProgressListDTO, TaskSearchParamsDTO},
    model::user::User,
};

/// Latest cached progress of several of the user's tasks, so clients can restore them in one request.
pub async fn execute(
    current_user: &User,
    params: TaskSearchParamsDTO,
) -> Result<ResponseDTO<TaskProgressListDTO>, ErrorDTO> {
    let ids: Vec<String> = params
        .ids
        .split(',')
        .map(str::trim)
        .filter(|id| !id.is_empty())
        .take(TASK_STATUS_LOOKUP_MAX)
        .map(str::to_string)
        .collect();
    let cached =
        match get_cached_task_statuses::<BroadcastMessage>(&Setting::new().redis_url, &ids).await {
            Ok(cached) => cached,
            Err(error) => {
                tracing::warn!("Failed to read cached task statuses: {}", error);
                Vec::new()
            }
        };
    let items = cached
        .into_iter()
        .flatten()
        .filter_map(|message| serde_json::from_value::<TaskProgress>(message.data).ok())
        .filter(|progress| progress.user_id == current_user.id)
        .collect();
    Ok(ResponseDTO::new(
        StatusCode::OK,
        TaskProgressListDTO { items },
    ))
}
