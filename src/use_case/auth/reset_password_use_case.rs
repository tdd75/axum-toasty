use crate::{
    core::{
        context::Context,
        dto::{error_dto::ErrorDTO, response_dto::ResponseDTO},
    },
    dto::auth_dto::ResetPasswordDTO,
    repository::user_repository,
    service::{
        auth::{session_service, verification_service},
        user_service,
    },
    util::auth::password::hash_password_string,
};
use axum::http::StatusCode;

pub async fn execute(
    context: &Context,
    dto: ResetPasswordDTO,
) -> Result<ResponseDTO<()>, ErrorDTO> {
    user_service::validate_password(&dto.new_password, &context.locale)?;
    let (mut user, _) =
        verification_service::check_reset_otp(context, &dto.email, &dto.otp).await?;

    user.password = hash_password_string(&dto.new_password)
        .await
        .map_err(ErrorDTO::map_internal_error)?;
    let user_id = user.id;
    let user = user_repository::update(context, user)
        .await
        .map_err(ErrorDTO::map_internal_error)?;
    // The emailed code proved ownership.
    if user.email_verified_at.is_none() {
        user_service::confirm_email(context, user).await?;
    }
    // Whoever knew the old password must not stay signed in.
    session_service::revoke_sessions(context, user_id).await?;

    tracing::info!("Password reset for user_id: {}", user_id);
    Ok(ResponseDTO::new(StatusCode::NO_CONTENT, ()))
}
