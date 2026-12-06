use axum::http::{HeaderMap, StatusCode};
use rust_i18n::t;

use crate::{
    core::{
        context::Context,
        dto::{error_dto::ErrorDTO, response_dto::ResponseDTO},
    },
    dto::auth_dto::{LoginDTO, TokenPairDTO},
    service::{auth_service, user_service},
    util::password::verify_password,
};

pub async fn execute(
    context: &Context,
    dto: LoginDTO,
    headers: HeaderMap,
) -> Result<ResponseDTO<TokenPairDTO>, ErrorDTO> {
    auth_service::check_turnstile(context, &headers, "login").await?;
    let user = user_service::find_by_email(context, &dto.email)
        .await?
        .ok_or_else(|| {
            // 404 lets the client offer to register this email.
            ErrorDTO::new(
                StatusCode::NOT_FOUND,
                t!("auth.email_not_registered", locale = &context.locale).to_string(),
            )
        })?;

    verify_password(&dto.password, &user.password)
        .await
        .map_err(|_| {
            ErrorDTO::new(
                StatusCode::UNAUTHORIZED,
                t!("auth.password_incorrect", locale = &context.locale).to_string(),
            )
        })?;

    auth_service::ensure_active(&user, StatusCode::FORBIDDEN, &context.locale)?;

    if user.email_verified_at.is_none() {
        // A fresh link each time, so an expired one never locks the owner out.
        if let Err(e) = user_service::send_verification_email(context, &user).await {
            tracing::warn!("Failed to queue verification email: {}", e.message);
        }
        return Err(ErrorDTO::new(
            StatusCode::FORBIDDEN,
            t!(
                "auth.email_unverified",
                locale = &context.locale,
                email = &user.email
            )
            .to_string(),
        ));
    }

    let (access, refresh): (String, String) =
        auth_service::generate_token_pair(user.id, dto.remember).await?;

    // Save refresh token to database
    auth_service::create_refresh_token_record(context, user.id, &refresh, &headers).await?;

    let response_data = TokenPairDTO {
        access: access.clone(),
        refresh: refresh.clone(),
    };

    let mut response_headers = HeaderMap::new();
    auth_service::set_auth_cookies(&mut response_headers, &access, &refresh, dto.remember);

    Ok(ResponseDTO::with_headers(
        StatusCode::OK,
        response_data,
        response_headers,
    ))
}
