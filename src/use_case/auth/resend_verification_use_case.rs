use axum::http::{HeaderMap, StatusCode};

use crate::{
    core::{
        context::Context,
        dto::{error_dto::ErrorDTO, response_dto::ResponseDTO},
    },
    dto::auth_dto::ResendVerificationDTO,
    service::{auth::verification_service, user_service},
};

/// Always 204, so the response never reveals whether the email is registered.
pub async fn execute(
    context: &Context,
    dto: ResendVerificationDTO,
    headers: HeaderMap,
) -> Result<ResponseDTO<()>, ErrorDTO> {
    verification_service::check_turnstile(context, &headers, "resend_verification").await?;
    let user = user_service::find_by_email(context, &dto.email)
        .await?
        .filter(|u| u.email_verified_at.is_none());
    if let Some(user) = user
        && let Err(e) = user_service::send_verification_email(context, &user).await
    {
        tracing::warn!("Failed to queue verification email: {}", e.message);
    }
    Ok(ResponseDTO::new(StatusCode::NO_CONTENT, ()))
}
