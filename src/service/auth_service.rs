use std::collections::HashMap;

use axum::http::{HeaderMap, StatusCode, header::HeaderValue};
use chrono::{Duration, Utc};
use http::header::{AUTHORIZATION, COOKIE};
use rust_i18n::t;

use crate::{
    config::setting::Setting,
    core::{context::Context, dto::error_dto::ErrorDTO},
    model::email_verify_code::EmailVerifyCode,
    model::password_reset_token::PasswordResetToken,
    model::refresh_token::RefreshToken,
    model::user::User,
    repository::{
        email_verify_code_repository, password_reset_repository, refresh_token_repository,
        user_repository,
    },
    util::{
        jwt::{ACCESS_TOKEN, REFRESH_TOKEN, decode_token, encode_session_token, encode_token},
        turnstile::TurnstileClient,
    },
};

#[derive(Debug, Clone, PartialEq)]
pub enum TokenType {
    Access,
    Refresh,
}

// ------------------------------------------------
// Token
// ------------------------------------------------

/// `remember` off marks the refresh token so every rotation keeps session-only cookies.
pub async fn generate_token_pair(
    user_id: i32,
    remember: bool,
) -> Result<(String, String), ErrorDTO> {
    let setting = Setting::new();

    let access_token = encode_token(
        user_id,
        ACCESS_TOKEN,
        Duration::seconds(setting.jwt_access_token_expires),
        &setting.jwt_secret,
    )
    .map_err(ErrorDTO::map_internal_error)?;

    let refresh_token = encode_session_token(
        user_id,
        REFRESH_TOKEN,
        Duration::seconds(setting.jwt_refresh_token_expires),
        &setting.jwt_secret,
        !remember,
    )
    .map_err(ErrorDTO::map_internal_error)?;

    Ok((access_token, refresh_token))
}

/// The signed-in user the auth layer attached to the request.
pub fn require_user(context: &Context) -> Result<&User, ErrorDTO> {
    context.user.as_ref().ok_or_else(|| {
        ErrorDTO::new(
            StatusCode::UNAUTHORIZED,
            t!("auth.user_not_authenticated", locale = &context.locale).to_string(),
        )
    })
}

/// Issues a token pair, records the refresh token and returns the auth cookies.
pub async fn start_session(
    context: &Context,
    user_id: i32,
    headers: &HeaderMap,
) -> Result<HeaderMap, ErrorDTO> {
    let (access, refresh) = generate_token_pair(user_id, true).await?;
    create_refresh_token_record(context, user_id, &refresh, headers).await?;
    let mut cookies = HeaderMap::new();
    set_auth_cookies(&mut cookies, &access, &refresh, true);
    Ok(cookies)
}

pub async fn create_refresh_token_record(
    context: &Context,
    user_id: i32,
    token: &str,
    headers: &HeaderMap,
) -> Result<RefreshToken, ErrorDTO> {
    let setting = Setting::new();
    let device_info = get_device_info(headers);
    let ip_address = get_client_ip(headers);
    let expires_at = Utc::now() + Duration::seconds(setting.jwt_refresh_token_expires);

    let refresh_token_record = RefreshToken {
        id: 0,
        user_id,
        token: token.to_string(),
        device_info,
        ip_address,
        expires_at: expires_at.to_rfc3339(),
        created_at: None,
        user: toasty::Deferred::default(),
    };

    refresh_token_repository::create(context, refresh_token_record)
        .await
        .map_err(ErrorDTO::map_internal_error)
}

/// Ends every session and pending reset code, e.g. after the password changes hands.
pub async fn revoke_sessions(context: &Context, user_id: i32) -> Result<(), ErrorDTO> {
    refresh_token_repository::delete_by_user_id(context, user_id)
        .await
        .map_err(ErrorDTO::map_internal_error)?;
    password_reset_repository::delete_by_user_id(context, user_id)
        .await
        .map_err(ErrorDTO::map_internal_error)
}

/// Locked accounts can neither sign in nor keep a session.
pub fn ensure_active(user: &User, status: StatusCode, locale: &str) -> Result<(), ErrorDTO> {
    if user.disabled_at.is_some() {
        return Err(ErrorDTO::new(
            status,
            t!("auth.account_disabled", locale = locale).to_string(),
        ));
    }
    Ok(())
}

pub async fn get_current_user(context: &Context, access_token: &str) -> Result<User, ErrorDTO> {
    let setting = Setting::new();

    let claims =
        decode_token(access_token, ACCESS_TOKEN, setting.jwt_secret.as_str()).map_err(|_| {
            ErrorDTO::new(
                StatusCode::UNAUTHORIZED,
                t!("authorization.invalid_token", locale = &context.locale).to_string(),
            )
        })?;

    let user = user_repository::find_by_id(context, claims.sub)
        .await
        .map_err(ErrorDTO::map_internal_error)?
        .ok_or_else(|| {
            ErrorDTO::new(
                StatusCode::UNAUTHORIZED,
                t!("authorization.user_not_found", locale = &context.locale).to_string(),
            )
        })?;
    if user.email_verified_at.is_none() {
        return Err(ErrorDTO::new(
            StatusCode::UNAUTHORIZED,
            t!("authorization.email_unverified", locale = &context.locale).to_string(),
        ));
    }
    ensure_active(&user, StatusCode::UNAUTHORIZED, &context.locale)?;

    Ok(user)
}

// ------------------------------------------------
// Tracking
// ------------------------------------------------

pub fn get_device_info(headers: &HeaderMap) -> Option<String> {
    headers
        .get("user-agent")
        .and_then(|v| v.to_str().ok())
        .map(|s| s.to_string())
}

pub fn get_client_ip(headers: &HeaderMap) -> Option<String> {
    // Try X-Forwarded-For header first (for proxied requests)
    if let Some(forwarded) = headers.get("x-forwarded-for")
        && let Ok(forwarded_str) = forwarded.to_str()
    {
        return Some(
            forwarded_str
                .split(',')
                .next()
                .unwrap_or("")
                .trim()
                .to_string(),
        );
    }

    // Try X-Real-IP header
    if let Some(real_ip) = headers.get("x-real-ip")
        && let Ok(ip_str) = real_ip.to_str()
    {
        return Some(ip_str.to_string());
    }

    None
}

// ------------------------------------------------
// Cookie & Header Token
// ------------------------------------------------

/// Without `remember`, the cookies have no Max-Age and end with the browser session.
pub fn set_auth_cookies(
    headers: &mut HeaderMap,
    access_token: &str,
    refresh_token: &str,
    remember: bool,
) {
    let setting = Setting::new();

    // Lax so links from other sites still open signed in.
    let cookie_attributes = "HttpOnly; SameSite=Lax; Secure";
    let max_age = |seconds: i64| {
        if remember {
            format!("Max-Age={seconds}; ")
        } else {
            String::new()
        }
    };

    // Set access token cookie
    let access_cookie = format!(
        "access_token={}; {}{}; Path=/",
        access_token,
        max_age(setting.jwt_access_token_expires),
        cookie_attributes
    );

    // Set refresh token cookie
    let refresh_cookie = format!(
        "refresh_token={}; {}{}; Path=/",
        refresh_token,
        max_age(setting.jwt_refresh_token_expires),
        cookie_attributes
    );

    if let Ok(access_header_value) = HeaderValue::from_str(&access_cookie) {
        headers.append("set-cookie", access_header_value);
    }

    if let Ok(refresh_header_value) = HeaderValue::from_str(&refresh_cookie) {
        headers.append("set-cookie", refresh_header_value);
    }
}

/// Whether a refresh token was issued with "remember me"; unreadable tokens count as remembered.
pub fn remembers(refresh_token: &str) -> bool {
    let setting = Setting::new();
    decode_token(refresh_token, REFRESH_TOKEN, &setting.jwt_secret)
        .map(|claims| !claims.session)
        .unwrap_or(true)
}

pub async fn extract_token_from_header_or_cookie(
    header_map: &HeaderMap,
    token_type: TokenType,
    locale: &str,
) -> Result<String, ErrorDTO> {
    let token_name = match token_type {
        TokenType::Access => "access_token",
        TokenType::Refresh => "refresh_token",
    };

    // Priority 1: Try to get token from cookie
    if let Some(token) = get_token_from_cookies(header_map, token_name)
        && !token.trim().is_empty()
    {
        return Ok(token);
    }

    // Priority 2: Try to get token from Authorization header (only for access tokens)
    if token_type == TokenType::Access
        && let Some(token) = get_token_from_headers(header_map, locale)?
        && !token.trim().is_empty()
    {
        return Ok(token);
    }

    // No token found anywhere
    let error_key = match token_type {
        TokenType::Access => "authorization.token_not_found",
        TokenType::Refresh => "auth.refresh_token_required",
    };

    Err(ErrorDTO::new(
        StatusCode::UNAUTHORIZED,
        t!(error_key, locale = locale).to_string(),
    ))
}

pub fn get_token_from_headers(
    header_map: &HeaderMap,
    locale: &str,
) -> Result<Option<String>, ErrorDTO> {
    if let Some(authorization) = header_map.get(AUTHORIZATION) {
        let auth_str = authorization.to_str().map_err(|_| {
            ErrorDTO::new(
                StatusCode::UNAUTHORIZED,
                t!("authorization.invalid_header", locale = locale).to_string(),
            )
        })?;

        if let Some(access_token) = auth_str.strip_prefix("Bearer ") {
            return Ok(Some(access_token.to_string()));
        }
    }

    Ok(None)
}

pub fn get_token_from_cookies(headers: &HeaderMap, token_name: &str) -> Option<String> {
    headers
        .get(COOKIE)
        .and_then(|cookie_header| cookie_header.to_str().ok())
        .and_then(|cookie_str| {
            cookie_str
                .split(';')
                .map(|cookie| cookie.trim())
                .find(|cookie| cookie.starts_with(&format!("{}=", token_name)))
                .map(|cookie| {
                    cookie
                        .trim_start_matches(&format!("{}=", token_name))
                        .to_string()
                })
        })
}

pub fn get_token_from_query_params(query_params: &str, token_name: &str) -> Option<String> {
    serde_urlencoded::from_str::<HashMap<String, String>>(query_params)
        .ok()
        .and_then(|params| params.get(token_name).cloned())
}

pub fn google_redirect_uri(setting: &Setting) -> String {
    format!(
        "{}/api/v1/auth/google/callback/",
        setting.app_url.trim_end_matches('/')
    )
}

pub const GOOGLE_STATE_COOKIE: &str = "google_oauth_state";

/// Short-lived, Lax so it survives the redirect back from Google.
pub fn google_state_cookie(state: &str, max_age: i64) -> String {
    format!(
        "{GOOGLE_STATE_COOKIE}={state}; Max-Age={max_age}; HttpOnly; SameSite=Lax; Secure; Path=/api/v1/auth/google/"
    )
}

pub fn read_cookie<'a>(headers: &'a HeaderMap, name: &str) -> Option<&'a str> {
    headers
        .get_all(axum::http::header::COOKIE)
        .iter()
        .filter_map(|value| value.to_str().ok())
        .flat_map(|value| value.split(';'))
        .filter_map(|pair| pair.trim().split_once('='))
        .find(|(key, _)| *key == name)
        .map(|(_, value)| value)
}

// ------------------------------------------------
// Password reset OTP
// ------------------------------------------------

pub const RESET_OTP_EXPIRES_MINUTES: i64 = 15;
pub const RESET_OTP_MAX_ATTEMPTS: i32 = 5;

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
    let user = crate::service::user_service::find_by_email(context, email)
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
    let user = crate::service::user_service::find_by_email(context, email)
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

// ------------------------------------------------
// Cloudflare Turnstile
// ------------------------------------------------

pub const TURNSTILE_HEADER: &str = "x-turnstile-token";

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
