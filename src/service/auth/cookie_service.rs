use std::collections::HashMap;

use axum::http::{HeaderMap, StatusCode, header::HeaderValue};
use http::header::{AUTHORIZATION, COOKIE};
use rust_i18n::t;

use crate::{
    config::setting::Setting,
    core::dto::error_dto::ErrorDTO,
    util::auth::jwt::{REFRESH_TOKEN, decode_token},
};

#[derive(Debug, Clone, PartialEq)]
pub enum TokenType {
    Access,
    Refresh,
}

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

/// Removes the sign-in cookies from the browser.
pub fn clear_auth_cookies(headers: &mut HeaderMap) {
    use axum::http::header::HeaderValue;

    // Clear access token cookie
    if let Ok(access_clear) =
        HeaderValue::from_str("access_token=; Max-Age=0; HttpOnly; SameSite=Strict; Path=/")
    {
        headers.append("set-cookie", access_clear);
    }

    // Clear refresh token cookie
    if let Ok(refresh_clear) =
        HeaderValue::from_str("refresh_token=; Max-Age=0; HttpOnly; SameSite=Strict; Path=/")
    {
        headers.append("set-cookie", refresh_clear);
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
