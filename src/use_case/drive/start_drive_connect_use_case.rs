use uuid::Uuid;

use crate::{
    config::setting::Setting,
    core::{context::Context, dto::error_dto::ErrorDTO},
    service::drive_service,
    util::google_drive,
};

pub struct DriveConnectStart {
    /// Sealed state for the callback cookie.
    pub cookie: String,
    pub url: String,
}

/// Builds the Google consent URL that grants the app access to the user's Drive.
pub fn execute(context: &Context, user_id: i32) -> Result<DriveConnectStart, ErrorDTO> {
    let credentials = drive_service::require_credentials(context)?;
    let state = Uuid::new_v4().simple().to_string();
    let cookie =
        drive_service::seal_state(user_id, &state).map_err(ErrorDTO::map_internal_error)?;
    let url = google_drive::authorize_url(
        &credentials.client_id,
        &drive_service::redirect_uri(&Setting::new()),
        &state,
    );
    Ok(DriveConnectStart { cookie, url })
}
