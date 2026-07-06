use axum::http::StatusCode;
use rust_i18n::t;
use uuid::Uuid;

use crate::{
    config::setting::Setting,
    core::{context::Context, dto::error_dto::ErrorDTO},
    service::auth_service,
    util::google_oauth,
};

pub struct GoogleLoginStart {
    pub state: String,
    pub url: String,
}

pub fn execute(context: &Context) -> Result<GoogleLoginStart, ErrorDTO> {
    let setting = Setting::new();
    let client_id = setting.google_client_id.as_deref().ok_or_else(|| {
        ErrorDTO::new(
            StatusCode::SERVICE_UNAVAILABLE,
            t!("auth.google_unavailable", locale = &context.locale).to_string(),
        )
    })?;
    let state = Uuid::new_v4().simple().to_string();
    let url = google_oauth::authorize_url(
        client_id,
        &auth_service::google_redirect_uri(&setting),
        &state,
    );
    Ok(GoogleLoginStart { state, url })
}
