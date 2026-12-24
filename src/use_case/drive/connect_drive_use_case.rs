use axum::http::StatusCode;
use rust_i18n::t;

use crate::{
    config::setting::Setting,
    core::{context::Context, dto::error_dto::ErrorDTO},
    model::drive_account::DriveAccount,
    repository::drive_account_repository,
    service::drive_service,
    util::google::{
        self,
        drive::{DriveClient, DriveEndpoints},
    },
};

/// Finishes the Google consent and stores the Drive connection for the user who started it.
pub async fn execute(
    context: &Context,
    code: &str,
    state: &str,
    cookie: Option<&str>,
) -> Result<(), ErrorDTO> {
    let failed = || {
        ErrorDTO::new(
            StatusCode::BAD_REQUEST,
            t!("drive.connect_failed", locale = &context.locale).to_string(),
        )
    };
    let (user_id, expected) = cookie
        .and_then(drive_service::open_state)
        .ok_or_else(failed)?;
    if code.is_empty() || state != expected {
        return Err(failed());
    }

    let credentials = drive_service::require_credentials(context)?;
    let endpoints = DriveEndpoints::from_setting(&Setting::new());
    let tokens = google::drive::exchange_code(
        &endpoints,
        &credentials.client_id,
        &credentials.client_secret,
        &drive_service::redirect_uri(&Setting::new()),
        code,
    )
    .await
    .map_err(|error| {
        tracing::warn!("Google Drive token exchange failed: {error}");
        failed()
    })?;
    let refresh_token = tokens.refresh_token.ok_or_else(failed)?;
    let email = DriveClient::new(endpoints, tokens.access_token)
        .email()
        .await
        .map_err(ErrorDTO::map_internal_error)?;
    let sealed = drive_service::seal_token(&refresh_token).map_err(ErrorDTO::map_internal_error)?;

    let stored = drive_account_repository::find_by_user(context, user_id)
        .await
        .map_err(ErrorDTO::map_internal_error)?;
    match stored {
        Some(account) => {
            drive_account_repository::update_credentials(context, account, email, sealed)
                .await
                .map_err(ErrorDTO::map_internal_error)?;
        }
        None => {
            drive_account_repository::create(
                context,
                DriveAccount {
                    user_id,
                    email,
                    refresh_token: sealed,
                    ..Default::default()
                },
            )
            .await
            .map_err(ErrorDTO::map_internal_error)?;
        }
    }
    Ok(())
}
