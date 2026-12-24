use crate::{
    constant::ROLE_USER,
    core::{
        context::Context,
        dto::{error_dto::ErrorDTO, response_dto::ResponseDTO},
    },
    dto::auth_dto::RegisterDTO,
    model::user::User,
    repository::user_repository,
    service::{auth::verification_service, user_service},
    util::auth::password::hash_password_string,
};
use axum::http::{HeaderMap, StatusCode};
use rust_i18n::t;

pub async fn execute(
    context: &Context,
    dto: RegisterDTO,
    headers: HeaderMap,
) -> Result<ResponseDTO<()>, ErrorDTO> {
    verification_service::check_turnstile(context, &headers, "register").await?;
    // Validate email format
    user_service::validate_email_format(&dto.email, &context.locale)?;

    // Validate password
    user_service::validate_password(&dto.password, &context.locale)?;

    let phone = user_service::normalize_phone(dto.phone.as_deref(), &context.locale)?;

    let email = user_service::normalize_email(&dto.email);
    if let Some(existing) = user_service::find_by_email(context, &email).await? {
        if existing.email_verified_at.is_some() {
            return Err(ErrorDTO::new(
                StatusCode::CONFLICT,
                t!("user.email_already_in_use", locale = &context.locale).to_string(),
            ));
        }
        // Nobody proved owning an unverified account, so a new sign-up replaces it.
        user_service::delete_user(context, existing.id).await?;
    }

    let hashed_password = hash_password_string(&dto.password)
        .await
        .map_err(ErrorDTO::map_internal_error)?;

    let user = User {
        email,
        password: hashed_password,
        role: ROLE_USER.to_string(),
        first_name: dto.first_name,
        last_name: dto.last_name,
        phone,
        ..Default::default()
    };
    let user = user_repository::create(context, user)
        .await
        .map_err(ErrorDTO::map_internal_error)?;

    // No session until the email link proves ownership; signing in later resends the link.
    if let Err(e) = user_service::send_verification_email(context, &user).await {
        tracing::warn!("Failed to queue verification email: {}", e.message);
    }
    Ok(ResponseDTO::new(StatusCode::ACCEPTED, ()))
}
