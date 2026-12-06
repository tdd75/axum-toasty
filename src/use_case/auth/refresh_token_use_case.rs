use axum::http::{HeaderMap, StatusCode};
use chrono::{Duration, Utc};
use rust_i18n::t;

use crate::{
    config::setting::Setting,
    core::{
        context::Context,
        dto::{error_dto::ErrorDTO, response_dto::ResponseDTO},
    },
    dto::auth_dto::{RefreshTokenDTO, TokenPairDTO},
    repository::{refresh_token_repository, user_repository},
    service::auth_service::{self, TokenType},
    util::jwt::{REFRESH_TOKEN, decode_token},
};

pub const REUSE_GRACE_SECONDS: i64 = 30;

pub async fn execute(
    context: &Context,
    dto: RefreshTokenDTO,
    headers: HeaderMap,
) -> Result<ResponseDTO<TokenPairDTO>, ErrorDTO> {
    // Priority 1: Check if token is provided in the request body
    let refresh_token = match dto.refresh_token {
        Some(token) => token,
        None => {
            // Priority 2: Try to get token from header or cookie
            auth_service::extract_token_from_header_or_cookie(
                &headers,
                TokenType::Refresh,
                &context.locale,
            )
            .await?
        }
    };
    let user_id = validate_jwt_token(&refresh_token, &context.locale)?;

    // Check if user exists
    let user = user_repository::find_by_id(context, user_id)
        .await
        .map_err(ErrorDTO::map_internal_error)?
        .ok_or_else(|| {
            ErrorDTO::new(
                StatusCode::UNAUTHORIZED,
                t!("auth.user_not_found", locale = &context.locale).to_string(),
            )
        })?;

    auth_service::ensure_active(&user, StatusCode::UNAUTHORIZED, &context.locale)?;

    // Check if refresh token exists and is valid in database
    let record = refresh_token_repository::find_by_user_and_token(context, user.id, &refresh_token)
        .await
        .map_err(ErrorDTO::map_internal_error)?
        .ok_or_else(|| {
            ErrorDTO::new(
                StatusCode::UNAUTHORIZED,
                t!("auth.refresh_token_invalid", locale = &context.locale).to_string(),
            )
        })?;

    // Parallel requests and tabs may refresh with the same token, so it lives on briefly.
    let grace_end = (Utc::now() + Duration::seconds(REUSE_GRACE_SECONDS)).to_rfc3339();
    refresh_token_repository::expire_by(context, record, &grace_end)
        .await
        .map_err(ErrorDTO::map_internal_error)?;

    // Generate new token pair, keeping the "remember me" choice
    let remember = auth_service::remembers(&refresh_token);
    let (new_access, new_refresh) = auth_service::generate_token_pair(user.id, remember).await?;

    // Save new refresh token to database
    auth_service::create_refresh_token_record(context, user.id, &new_refresh, &headers).await?;

    let response_data = TokenPairDTO {
        access: new_access.clone(),
        refresh: new_refresh.clone(),
    };

    let mut response_headers = HeaderMap::new();
    auth_service::set_auth_cookies(&mut response_headers, &new_access, &new_refresh, remember);

    Ok(ResponseDTO::with_headers(
        StatusCode::OK,
        response_data,
        response_headers,
    ))
}

fn validate_jwt_token(refresh_token: &str, locale: &str) -> Result<i32, ErrorDTO> {
    let setting = Setting::new();
    let claims = decode_token(refresh_token, REFRESH_TOKEN, &setting.jwt_secret).map_err(|_| {
        ErrorDTO::new(
            StatusCode::UNAUTHORIZED,
            t!("auth.refresh_token_invalid", locale = locale).to_string(),
        )
    })?;

    Ok(claims.sub)
}
