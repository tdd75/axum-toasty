use axum::http::StatusCode;
use rust_i18n::t;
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

/// Signs one device out; it is told at once if it is online.
pub async fn execute(context: &Context, session_id: Uuid) -> Result<ResponseDTO<()>, ErrorDTO> {
    let user = session_service::require_user(context)?;
    user_session_repository::find_by_id(context, session_id)
        .await
        .map_err(ErrorDTO::map_internal_error)?
        .filter(|session| session.user_id == user.id)
        .ok_or_else(|| {
            ErrorDTO::new(
                StatusCode::NOT_FOUND,
                t!("session.not_found", locale = &context.locale).to_string(),
            )
        })?;
    session_service::end_sessions(context, &[session_id]).await?;
    sessions::sign_out(user.id, &[session_id]);
    Ok(ResponseDTO::new(StatusCode::NO_CONTENT, ()))
}
