use axum::http::StatusCode;
use uuid::Uuid;

use crate::{
    core::{
        broadcast::sessions,
        context::Context,
        dto::{error_dto::ErrorDTO, response_dto::ResponseDTO},
    },
    repository::auth::user_session_repository,
    service::auth::session_service,
};

/// Signs every device out except the one asking.
pub async fn execute(context: &Context) -> Result<ResponseDTO<()>, ErrorDTO> {
    let user = session_service::require_user(context)?;
    let others: Vec<Uuid> = user_session_repository::find_active_by_user(context, user.id)
        .await
        .map_err(ErrorDTO::map_internal_error)?
        .into_iter()
        .map(|session| session.id)
        .filter(|id| Some(*id) != context.session_id)
        .collect();
    session_service::end_sessions(context, &others).await?;
    sessions::sign_out(user.id, &others);
    Ok(ResponseDTO::new(StatusCode::NO_CONTENT, ()))
}
