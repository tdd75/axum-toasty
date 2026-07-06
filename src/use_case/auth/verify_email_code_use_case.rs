use axum::http::{HeaderMap, StatusCode};

use crate::{
    core::{
        context::Context,
        dto::{error_dto::ErrorDTO, response_dto::ResponseDTO},
    },
    dto::auth_dto::{VerifyEmailCodeDTO, VerifyEmailResultDTO},
    service::{auth_service, user_service},
};

pub async fn execute(
    context: &Context,
    dto: VerifyEmailCodeDTO,
    headers: &HeaderMap,
) -> Result<ResponseDTO<VerifyEmailResultDTO>, ErrorDTO> {
    // Reopening the link after it worked lands on "already verified", not an error.
    let verified = user_service::find_by_email(context, &dto.email)
        .await?
        .is_some_and(|u| u.email_verified_at.is_some());
    if verified {
        return Ok(ResponseDTO::new(
            StatusCode::OK,
            VerifyEmailResultDTO { signed_in: false },
        ));
    }
    let user = auth_service::check_verify_code(context, &dto.email, &dto.code).await?;
    auth_service::ensure_active(&user, StatusCode::FORBIDDEN, &context.locale)?;
    let user = user_service::confirm_email(context, user).await?;
    let cookies = auth_service::start_session(context, user.id, headers).await?;
    Ok(ResponseDTO::with_headers(
        StatusCode::OK,
        VerifyEmailResultDTO { signed_in: true },
        cookies,
    ))
}
