use axum::http::{HeaderMap, StatusCode};
use chrono::Utc;
use rust_i18n::t;

use crate::{
    config::setting::Setting,
    constant::{RESET_OTP_MAX_ATTEMPTS, TURNSTILE_HEADER},
    core::{context::Context, dto::error_dto::ErrorDTO},
    model::{
        auth::email_verify_code::EmailVerifyCode, auth::password_reset_token::PasswordResetToken,
        user::User,
    },
    repository::auth::{email_verify_code_repository, password_reset_repository},
    service::{auth::client_service::get_client_ip, user_service},
    util::auth::turnstile::TurnstileClient,
};

/// Checks a reset code; a wrong guess is counted and the code is dropped once attempts run out.
/// Callers should mark their response with `CommitOnClientError` so the count survives the 4xx.
pub async fn check_reset_otp(
    context: &Context,
    email: &str,
    otp: &str,
) -> Result<(User, PasswordResetToken), ErrorDTO> {
    let locale = context.locale.as_str();
    let invalid = || {
        ErrorDTO::new(
            StatusCode::BAD_REQUEST,
            t!("auth.invalid_email_or_otp", locale = locale).to_string(),
        )
    };
    let user = user_service::find_by_email(context, email)
        .await?
        .ok_or_else(invalid)?;
    let mut token = password_reset_repository::find_by_user_id(context, user.id)
        .await
        .map_err(ErrorDTO::map_internal_error)?
        .ok_or_else(invalid)?;

    if token.expires_at < Utc::now().to_rfc3339() {
        password_reset_repository::delete(context, token)
            .await
            .map_err(ErrorDTO::map_internal_error)?;
        return Err(ErrorDTO::new(
            StatusCode::BAD_REQUEST,
            t!("auth.otp_expired", locale = locale).to_string(),
        ));
    }

    if token.token != otp.trim() {
        token.retry_count += 1;
        if token.retry_count >= RESET_OTP_MAX_ATTEMPTS {
            password_reset_repository::delete(context, token)
                .await
                .map_err(ErrorDTO::map_internal_error)?;
            return Err(ErrorDTO::new(
                StatusCode::BAD_REQUEST,
                t!(
                    "auth.otp_max_attempts_exceeded",
                    max = RESET_OTP_MAX_ATTEMPTS,
                    locale = locale
                )
                .to_string(),
            ));
        }
        password_reset_repository::update(context, token)
            .await
            .map_err(ErrorDTO::map_internal_error)?;
        return Err(invalid());
    }

    Ok((user, token))
}

/// Returns the unverified user whose emailed sign-up code matches.
pub async fn check_verify_code(
    context: &Context,
    email: &str,
    code: &str,
) -> Result<User, ErrorDTO> {
    let locale = context.locale.as_str();
    let invalid = || {
        ErrorDTO::new(
            StatusCode::BAD_REQUEST,
            t!("auth.invalid_email_or_otp", locale = locale).to_string(),
        )
    };
    let user = user_service::find_by_email(context, email)
        .await?
        .filter(|u| u.email_verified_at.is_none())
        .ok_or_else(invalid)?;
    let mut stored: EmailVerifyCode =
        email_verify_code_repository::find_by_user_id(context, user.id)
            .await
            .map_err(ErrorDTO::map_internal_error)?
            .ok_or_else(invalid)?;

    if stored.expires_at < Utc::now().to_rfc3339() {
        email_verify_code_repository::delete_by_user_id(context, user.id)
            .await
            .map_err(ErrorDTO::map_internal_error)?;
        return Err(ErrorDTO::new(
            StatusCode::BAD_REQUEST,
            t!("auth.otp_expired", locale = locale).to_string(),
        ));
    }

    if stored.code != code.trim() {
        stored.retry_count += 1;
        if stored.retry_count >= RESET_OTP_MAX_ATTEMPTS {
            email_verify_code_repository::delete_by_user_id(context, user.id)
                .await
                .map_err(ErrorDTO::map_internal_error)?;
            return Err(ErrorDTO::new(
                StatusCode::BAD_REQUEST,
                t!(
                    "auth.otp_max_attempts_exceeded",
                    max = RESET_OTP_MAX_ATTEMPTS,
                    locale = locale
                )
                .to_string(),
            ));
        }
        email_verify_code_repository::update_retry_count(context, stored)
            .await
            .map_err(ErrorDTO::map_internal_error)?;
        return Err(invalid());
    }

    Ok(user)
}

/// Rejects likely bots on public auth forms; a no-op when no secret is configured.
pub async fn check_turnstile(
    context: &Context,
    headers: &HeaderMap,
    action: &str,
) -> Result<(), ErrorDTO> {
    let Some(secret) = Setting::new().turnstile_secret_key else {
        return Ok(());
    };
    let rejected = || {
        ErrorDTO::new(
            StatusCode::BAD_REQUEST,
            t!("auth.captcha_failed", locale = context.locale.as_str()).to_string(),
        )
    };
    let token = headers
        .get(TURNSTILE_HEADER)
        .and_then(|v| v.to_str().ok())
        .filter(|t| !t.is_empty())
        .ok_or_else(rejected)?;
    let ip = get_client_ip(headers);
    match TurnstileClient::new(secret)
        .verify(token, action, ip.as_deref())
        .await
    {
        Ok(true) => Ok(()),
        Ok(false) => Err(rejected()),
        // Cloudflare being unreachable should not lock everyone out.
        Err(e) => {
            tracing::warn!("Turnstile check skipped: {e}");
            Ok(())
        }
    }
}
