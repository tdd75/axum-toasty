use axum::http::StatusCode;

use crate::{
    config::setting::Setting,
    core::{
        context::Context,
        dto::{error_dto::ErrorDTO, response_dto::ResponseDTO},
    },
    service::drive_service,
    util::google_drive::{self, DriveEndpoints},
};

/// Disconnects Google Drive and withdraws the app's access; copied files are kept on both sides.
pub async fn execute(context: &Context, user_id: i32) -> Result<ResponseDTO<()>, ErrorDTO> {
    let account = drive_service::find_account(context, user_id).await?;
    if drive_service::credentials(&Setting::new()).is_some()
        && let Ok(token) = drive_service::open_token(&account.refresh_token)
        && let Err(error) =
            google_drive::revoke(&DriveEndpoints::from_setting(&Setting::new()), &token).await
    {
        tracing::warn!("Could not revoke Google Drive access: {error}");
    }
    drive_service::disconnect(context, user_id)
        .await
        .map_err(ErrorDTO::map_internal_error)?;
    Ok(ResponseDTO::new(StatusCode::NO_CONTENT, ()))
}
