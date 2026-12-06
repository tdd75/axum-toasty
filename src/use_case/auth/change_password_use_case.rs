use axum::http::{HeaderMap, StatusCode};
use rust_i18n::t;

use crate::{
    core::{
        context::Context,
        dto::{error_dto::ErrorDTO, response_dto::ResponseDTO},
    },
    dto::auth_dto::ChangePasswordDTO,
    repository::user_repository,
    service::{auth_service, user_service},
    util::password::{hash_password_string, verify_password},
};

pub async fn execute(
    context: &Context,
    dto: ChangePasswordDTO,
    headers: HeaderMap,
) -> Result<ResponseDTO<()>, ErrorDTO> {
    // Get current user from context
    let current_user = context.user.as_ref().ok_or_else(|| {
        ErrorDTO::new(
            StatusCode::UNAUTHORIZED,
            t!("auth.user_not_authenticated", locale = &context.locale).to_string(),
        )
    })?;
    // Accounts without a password (seeded or Google) set their first one directly.
    if user_service::has_password(current_user) {
        verify_password(&dto.old_password, &current_user.password)
            .await
            .map_err(|_| {
                ErrorDTO::new(
                    StatusCode::BAD_REQUEST,
                    t!("auth.password_incorrect", locale = &context.locale).to_string(),
                )
            })?;
    }

    // Hash new password
    let hashed_password = hash_password_string(&dto.new_password)
        .await
        .map_err(ErrorDTO::map_internal_error)?;

    // Update user password
    let mut user = current_user.clone();
    user.password = hashed_password;

    let user = user_repository::update(context, user)
        .await
        .map_err(ErrorDTO::map_internal_error)?;

    // Sign out every other device, then keep this one signed in with fresh tokens.
    let remember =
        auth_service::read_cookie(&headers, "refresh_token").is_none_or(auth_service::remembers);
    auth_service::revoke_sessions(context, user.id).await?;
    let (access, refresh) = auth_service::generate_token_pair(user.id, remember).await?;
    auth_service::create_refresh_token_record(context, user.id, &refresh, &headers).await?;
    let mut cookies = HeaderMap::new();
    auth_service::set_auth_cookies(&mut cookies, &access, &refresh, remember);

    Ok(ResponseDTO::with_headers(
        StatusCode::NO_CONTENT,
        (),
        cookies,
    ))
}
