use axum::http::{HeaderMap, StatusCode};
use rust_i18n::t;

use crate::{
    constant::ROLE_ADMIN,
    core::{
        context::Context,
        dto::{error_dto::ErrorDTO, response_dto::ResponseDTO},
    },
    dto::user_dto::DeleteAccountDTO,
    model::user::User,
    service::{auth::cookie_service, user_service},
    util::auth::password::verify_password,
};

/// Deletes the signed-in user's account with all of its data and signs every device out.
pub async fn execute(
    context: &Context,
    dto: DeleteAccountDTO,
) -> Result<ResponseDTO<()>, ErrorDTO> {
    let user = context.user.clone().ok_or_else(|| {
        ErrorDTO::new(
            StatusCode::UNAUTHORIZED,
            t!("auth.user_not_authenticated", locale = &context.locale).to_string(),
        )
    })?;
    // An admin is removed by another admin, so the panel is never left without one.
    if user.role == ROLE_ADMIN {
        return Err(ErrorDTO::new(
            StatusCode::BAD_REQUEST,
            t!("user.cannot_delete_self", locale = &context.locale).to_string(),
        ));
    }
    if !confirmed(&user, &dto.confirmation).await {
        return Err(ErrorDTO::new(
            StatusCode::BAD_REQUEST,
            t!(
                "user.delete_confirmation_incorrect",
                locale = &context.locale
            )
            .to_string(),
        ));
    }

    user_service::delete_user(context, user.id).await?;
    let mut headers = HeaderMap::new();
    cookie_service::clear_auth_cookies(&mut headers);
    Ok(ResponseDTO::with_headers(
        StatusCode::NO_CONTENT,
        (),
        headers,
    ))
}

async fn confirmed(user: &User, confirmation: &str) -> bool {
    if user_service::has_password(user) {
        verify_password(confirmation, &user.password).await.is_ok()
    } else {
        confirmation.trim().eq_ignore_ascii_case(&user.email)
    }
}
