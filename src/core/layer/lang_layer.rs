use axum::{extract::Request, http, http::StatusCode, middleware::Next, response::Response};
use http::HeaderMap;
use rust_i18n::t;
use std::collections::HashMap;

use crate::core::{dto::error_dto::ErrorDTO, translation::language::Language};

#[derive(Clone, Debug)]
pub struct RequestLocale(String);

impl RequestLocale {
    pub fn new(locale: impl Into<String>) -> Self {
        Self(locale.into())
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

pub async fn lang_middleware(mut req: Request, next: Next) -> Result<Response, ErrorDTO> {
    let locale = get_request_locale(&req)?;
    req.extensions_mut().insert(locale);

    Ok(next.run(req).await)
}

pub fn get_request_locale(req: &Request) -> Result<RequestLocale, ErrorDTO> {
    if let Some(locale) = get_locale_from_query_params(req.uri().query()) {
        return Ok(RequestLocale::new(locale));
    }

    let accept_language = get_accept_language(req.headers())?.unwrap_or("en".to_string());
    let lang = Language::from_accept_language(accept_language.as_str());
    Ok(RequestLocale::new(lang.to_locale()))
}

pub fn get_locale_from_query_params(query: Option<&str>) -> Option<String> {
    let query = query?;
    let params = serde_urlencoded::from_str::<HashMap<String, String>>(query).ok()?;
    let lang = params.get("lang")?;
    Some(Language::from_accept_language(lang).to_locale().to_string())
}

pub fn get_accept_language(header_map: &HeaderMap) -> Result<Option<String>, ErrorDTO> {
    if let Some(lang_header) = header_map.get("Accept-Language") {
        let lang_str = lang_header.to_str().map_err(|_| {
            ErrorDTO::new(
                StatusCode::BAD_REQUEST,
                t!("language.invalid_header", locale = "en").to_string(),
            )
        })?;
        Ok(Some(lang_str.to_string()))
    } else {
        Ok(None)
    }
}
