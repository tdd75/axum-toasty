use axum::http::StatusCode;

use crate::{
    core::{
        context::Context,
        dto::{error_dto::ErrorDTO, response_dto::ResponseDTO},
    },
    dto::auth_dto::VerifyResetOtpDTO,
    service::auth::verification_service,
};

/// Confirms the code before the client asks for a new password; the code stays valid for reset.
pub async fn execute(
    context: &Context,
    dto: VerifyResetOtpDTO,
) -> Result<ResponseDTO<()>, ErrorDTO> {
    verification_service::check_reset_otp(context, &dto.email, &dto.otp).await?;
    Ok(ResponseDTO::new(StatusCode::NO_CONTENT, ()))
}
