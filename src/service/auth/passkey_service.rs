use axum::http::StatusCode;
use rust_i18n::t;
use serde::{Serialize, de::DeserializeOwned};
use uuid::Uuid;
use webauthn_rs::Webauthn;

use crate::{
    config::setting::Setting,
    core::{context::Context, dto::error_dto::ErrorDTO},
    model::auth::passkey_challenge::PasskeyChallenge,
    repository::{auth::passkey_challenge_repository, auth::passkey_repository},
    util::auth::webauthn,
};

pub const CHALLENGE_EXPIRES_MINUTES: i64 = 5;

pub fn relying_party() -> Result<Webauthn, ErrorDTO> {
    webauthn::relying_party(&Setting::new().app_url).map_err(ErrorDTO::map_internal_error)
}

/// The handle the user's passkeys already carry, else the user id.
pub async fn user_handle(context: &Context, user_id: Uuid) -> Result<Uuid, ErrorDTO> {
    Ok(passkey_repository::find_by_user(context, user_id)
        .await
        .map_err(ErrorDTO::map_internal_error)?
        .first()
        .map_or(user_id, |passkey| passkey.user_handle))
}

pub fn invalid(context: &Context) -> ErrorDTO {
    ErrorDTO::new(
        StatusCode::BAD_REQUEST,
        t!("passkey.invalid", locale = &context.locale).to_string(),
    )
}

/// Stores ceremony state and returns the token the client sends back with its answer.
pub async fn save_challenge<T: Serialize>(
    context: &Context,
    user_id: Option<Uuid>,
    state: &T,
) -> Result<String, ErrorDTO> {
    let token = uuid::Uuid::new_v4().to_string();
    let expires_at = chrono::Utc::now() + chrono::Duration::minutes(CHALLENGE_EXPIRES_MINUTES);
    passkey_challenge_repository::create(
        context,
        PasskeyChallenge {
            token: token.clone(),
            user_id,
            state: serde_json::to_string(state).map_err(ErrorDTO::map_internal_error)?,
            expires_at: expires_at.to_rfc3339(),
            ..Default::default()
        },
    )
    .await
    .map_err(ErrorDTO::map_internal_error)?;
    Ok(token)
}

/// Consumes the ceremony state for `token`, returning its user and state.
pub async fn take_challenge<T: DeserializeOwned>(
    context: &Context,
    token: &str,
) -> Result<(Option<Uuid>, T), ErrorDTO> {
    let challenge = passkey_challenge_repository::take(context, token)
        .await
        .map_err(ErrorDTO::map_internal_error)?
        .ok_or_else(|| {
            ErrorDTO::new(
                StatusCode::BAD_REQUEST,
                t!("passkey.expired", locale = &context.locale).to_string(),
            )
        })?;
    let state = serde_json::from_str(&challenge.state).map_err(ErrorDTO::map_internal_error)?;
    Ok((challenge.user_id, state))
}
