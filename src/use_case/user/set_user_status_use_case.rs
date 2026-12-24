use axum::http::StatusCode;
use uuid::Uuid;

use crate::{
    core::{
        context::Context,
        dto::{error_dto::ErrorDTO, response_dto::ResponseDTO},
    },
    dto::user_dto::{UserDTO, UserStatusDTO},
    repository::user_repository,
    service::{auth::session_service, user_service},
};

/// Locks or unlocks an account; locking also ends its sessions.
pub async fn execute(
    context: &Context,
    user_id: Uuid,
    dto: UserStatusDTO,
) -> Result<ResponseDTO<UserDTO>, ErrorDTO> {
    user_service::ensure_not_self(context, user_id, "user.cannot_disable_self")?;
    let mut user = user_service::read(context, user_id).await?;
    if dto.active {
        user.disabled_at = None;
    } else if user.disabled_at.is_none() {
        user.disabled_at = Some(chrono::Utc::now().to_rfc3339());
    }
    let user = user_repository::update(context, user)
        .await
        .map_err(ErrorDTO::map_internal_error)?;
    if !dto.active {
        session_service::revoke_sessions(context, user.id).await?;
    }
    Ok(ResponseDTO::new(
        StatusCode::OK,
        user_service::admin_dto(context, &user).await?,
    ))
}
