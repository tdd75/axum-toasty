use axum::http::{HeaderMap, StatusCode};
use rust_i18n::t;

use crate::{
    config::setting::Setting,
    constant::ROLE_USER,
    core::{context::Context, dto::error_dto::ErrorDTO},
    model::user::User,
    repository::user_repository,
    service::{auth_service, user_service},
    util::google_oauth::{self, GoogleProfile},
};

/// Finishes the Google redirect and returns the auth cookies to set.
pub async fn execute(
    context: &Context,
    code: &str,
    state: &str,
    expected_state: Option<&str>,
    headers: &HeaderMap,
) -> Result<HeaderMap, ErrorDTO> {
    let failed = || {
        ErrorDTO::new(
            StatusCode::BAD_REQUEST,
            t!("auth.google_failed", locale = &context.locale).to_string(),
        )
    };
    if expected_state != Some(state) {
        return Err(failed());
    }
    let setting = Setting::new();
    let (Some(client_id), Some(client_secret)) = (
        setting.google_client_id.as_deref(),
        setting.google_client_secret.as_deref(),
    ) else {
        return Err(ErrorDTO::new(
            StatusCode::SERVICE_UNAVAILABLE,
            t!("auth.google_unavailable", locale = &context.locale).to_string(),
        ));
    };
    let profile = google_oauth::fetch_profile(
        setting.google_api_url.as_deref(),
        client_id,
        client_secret,
        &auth_service::google_redirect_uri(&setting),
        code,
    )
    .await
    .map_err(|e| {
        tracing::warn!("Google sign-in failed: {e}");
        failed()
    })?;
    sign_in(context, profile, headers).await
}

/// Signs in the account for a Google profile, creating it on first use.
pub async fn sign_in(
    context: &Context,
    profile: GoogleProfile,
    headers: &HeaderMap,
) -> Result<HeaderMap, ErrorDTO> {
    if !profile.email_verified {
        return Err(ErrorDTO::new(
            StatusCode::BAD_REQUEST,
            t!("auth.google_failed", locale = &context.locale).to_string(),
        ));
    }
    let email = user_service::normalize_email(&profile.email);
    let now = Some(chrono::Utc::now().to_rfc3339());
    let mut existing = user_service::find_by_email(context, &email).await?;
    if let Some(user) = existing
        .take_if(|user| user.email_verified_at.is_none() && user_service::has_password(user))
    {
        // Anyone could have registered this email unverified; start clean for its real owner.
        user_service::delete_user(context, user.id).await?;
    }
    let user = match existing {
        Some(mut user) => {
            if user.email_verified_at.is_none() {
                user = user_service::confirm_email(context, user).await?;
            }
            // Google has proven ownership; keep any avatar the user picked.
            let set_avatar = user.avatar.is_none() && profile.picture.is_some();
            if set_avatar {
                user.avatar = profile.picture;
            }
            if set_avatar || user.google_linked_at.is_none() {
                user.google_linked_at = user.google_linked_at.or(now);
                user = user_repository::update(context, user)
                    .await
                    .map_err(ErrorDTO::map_internal_error)?;
            }
            user
        }
        None => user_repository::create(
            context,
            User {
                email,
                first_name: profile.given_name,
                last_name: profile.family_name,
                avatar: profile.picture,
                role: ROLE_USER.to_string(),
                email_verified_at: now.clone(),
                google_linked_at: now,
                ..Default::default()
            },
        )
        .await
        .map_err(ErrorDTO::map_internal_error)?,
    };

    auth_service::ensure_active(&user, StatusCode::FORBIDDEN, &context.locale)?;
    let (access, refresh) = auth_service::generate_token_pair(user.id, true).await?;
    auth_service::create_refresh_token_record(context, user.id, &refresh, headers).await?;
    let mut cookies = HeaderMap::new();
    auth_service::set_auth_cookies(&mut cookies, &access, &refresh, true);
    Ok(cookies)
}
