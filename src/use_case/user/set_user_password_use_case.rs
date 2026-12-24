use axum::http::StatusCode;
use uuid::Uuid;

use crate::{
    core::{
        context::Context,
        dto::{error_dto::ErrorDTO, response_dto::ResponseDTO},
    },
    dto::user_dto::{UserDTO, UserPasswordDTO},
    repository::user_repository,
    service::{auth::session_service, user_service},
    util::auth::password,
};

/// Sets a new password and signs the user out everywhere.
pub async fn execute(
    context: &Context,
    user_id: Uuid,
    dto: UserPasswordDTO,
) -> Result<ResponseDTO<UserDTO>, ErrorDTO> {
    let mut user = user_service::read(context, user_id).await?;
    password::validate_password_strength(&dto.password)
        .map_err(|e| ErrorDTO::new(StatusCode::BAD_REQUEST, e.to_string()))?;
    user.password = password::hash_password_string(&dto.password)
        .await
        .map_err(ErrorDTO::map_internal_error)?;
    let user = user_repository::update(context, user)
        .await
        .map_err(ErrorDTO::map_internal_error)?;
    session_service::revoke_sessions(context, user.id).await?;
    Ok(ResponseDTO::new(
        StatusCode::OK,
        user_service::admin_dto(context, &user).await?,
    ))
}
