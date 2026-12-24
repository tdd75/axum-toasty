use axum::http::StatusCode;
use rust_i18n::t;
use uuid::Uuid;

use crate::{
    config::setting::Setting,
    core::{context::Context, dto::error_dto::ErrorDTO},
    model::drive_account::DriveAccount,
    repository::drive_account_repository,
    util::{
        google::{
            self,
            drive::{AccessRevoked, DriveClient, DriveEndpoints},
        },
        secret,
    },
};

pub const STATE_COOKIE: &str = "drive_oauth_state";
const TOKEN_PURPOSE: &str = "drive-refresh-token";
const STATE_PURPOSE: &str = "drive-oauth-state";

pub struct Credentials {
    pub client_id: String,
    pub client_secret: String,
}

pub fn credentials(setting: &Setting) -> Option<Credentials> {
    Some(Credentials {
        client_id: setting.google_client_id.clone()?,
        client_secret: setting.google_client_secret.clone()?,
    })
}

pub fn require_credentials(context: &Context) -> Result<Credentials, ErrorDTO> {
    credentials(&Setting::new()).ok_or_else(|| {
        ErrorDTO::new(
            StatusCode::SERVICE_UNAVAILABLE,
            t!("drive.unavailable", locale = &context.locale).to_string(),
        )
    })
}

pub fn redirect_uri(setting: &Setting) -> String {
    format!(
        "{}/api/v1/drive/callback/",
        setting.app_url.trim_end_matches('/')
    )
}

/// Short-lived, Lax so it survives the redirect back from Google.
pub fn state_cookie(value: &str, max_age: i64) -> String {
    format!(
        "{STATE_COOKIE}={value}; Max-Age={max_age}; HttpOnly; SameSite=Lax; Secure; Path=/api/v1/drive/callback/"
    )
}

/// Binds the OAuth state to the user, since auth cookies are not sent on the way back.
pub fn seal_state(user_id: Uuid, state: &str) -> eyre::Result<String> {
    secret::seal(
        &Setting::new().jwt_secret,
        STATE_PURPOSE,
        &format!("{user_id}:{state}"),
    )
}

pub fn open_state(sealed: &str) -> Option<(Uuid, String)> {
    let opened = secret::open(&Setting::new().jwt_secret, STATE_PURPOSE, sealed).ok()?;
    let (user_id, state) = opened.split_once(':')?;
    Some((user_id.parse().ok()?, state.to_string()))
}

pub fn seal_token(token: &str) -> eyre::Result<String> {
    secret::seal(&Setting::new().jwt_secret, TOKEN_PURPOSE, token)
}

pub fn open_token(sealed: &str) -> eyre::Result<String> {
    secret::open(&Setting::new().jwt_secret, TOKEN_PURPOSE, sealed)
}

pub async fn find_account(context: &Context, user_id: Uuid) -> Result<DriveAccount, ErrorDTO> {
    drive_account_repository::find_by_user(context, user_id)
        .await
        .map_err(ErrorDTO::map_internal_error)?
        .ok_or_else(|| {
            ErrorDTO::new(
                StatusCode::BAD_REQUEST,
                t!("drive.not_connected", locale = &context.locale).to_string(),
            )
        })
}

/// A client with a fresh access token for the account.
pub async fn client(
    endpoints: &DriveEndpoints,
    credentials: &Credentials,
    account: &DriveAccount,
) -> eyre::Result<DriveClient> {
    let refresh_token = open_token(&account.refresh_token)?;
    let access_token = google::drive::refresh_access_token(
        endpoints,
        &credentials.client_id,
        &credentials.client_secret,
        &refresh_token,
    )
    .await?;
    Ok(DriveClient::new(endpoints.clone(), access_token))
}

/// Maps a failed token refresh to an error asking the user to reconnect.
pub fn client_error(context: &Context, error: eyre::Report) -> ErrorDTO {
    if error.downcast_ref::<AccessRevoked>().is_some() {
        return ErrorDTO::new(
            StatusCode::BAD_REQUEST,
            t!("drive.reconnect", locale = &context.locale).to_string(),
        );
    }
    ErrorDTO::map_internal_error(error)
}

/// Forgets the connection; copied files stay in the app and on Drive.
pub async fn disconnect(context: &Context, user_id: Uuid) -> eyre::Result<()> {
    drive_account_repository::delete_by_user_id(context, user_id).await
}
