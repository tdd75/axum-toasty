use regex::Regex;
use rust_i18n::t;
use std::collections::HashMap;

use crate::{
    config::setting::{MessageType, Setting},
    constant::UploadKind,
    constant::{EMAIL_VERIFY_EXPIRES_HOURS, ROLES},
    core::{
        r#async::{TaskPriority, TaskType, publish_task, publish_task_with_priority},
        context::Context,
        dto::error_dto::ErrorDTO,
        template::engine::{EmailMessage, greeting, render_email},
    },
    dto::user_dto::{UserDTO, UserSecurityDTO, UserStorageDTO, UserWithRelations},
    model::email_verify_code::EmailVerifyCode,
    model::user::User,
    repository::{
        email_verify_code_repository, folder_repository, passkey_repository,
        password_reset_repository, player_state_repository,
        refresh_token_repository::{self, RefreshTokenSearchParams},
        upload_repository,
        user_repository::{self, UserSearchParams},
    },
    service::upload_service,
};
use axum::http::StatusCode;

pub async fn read(context: &Context, user_id: i32) -> Result<User, ErrorDTO> {
    let user = user_repository::find_by_id(context, user_id)
        .await
        .map_err(ErrorDTO::map_internal_error)?;

    user.ok_or_else(|| {
        ErrorDTO::new(
            StatusCode::NOT_FOUND,
            t!(
                "user.not_found_with_id",
                id = user_id,
                locale = &context.locale
            )
            .to_string(),
        )
    })
}

pub async fn build_user_map(
    context: &Context,
    user_ids: &[i32],
) -> Result<HashMap<i32, User>, ErrorDTO> {
    let (users, _) = user_repository::search(
        context,
        &UserSearchParams {
            ids: Some(user_ids),
            ..Default::default()
        },
    )
    .await
    .map_err(ErrorDTO::map_internal_error)?;

    let user_map: HashMap<i32, User> = users.into_iter().map(|user| (user.id, user)).collect();

    Ok(user_map)
}

// ------------------------------------------------
// Serialization
// ------------------------------------------------

pub async fn models_to_dtos(context: &Context, users: &[User]) -> Result<Vec<UserDTO>, ErrorDTO> {
    let created_user_ids: Vec<i32> = users.iter().filter_map(|u| u.created_user_id).collect();
    let updated_user_ids: Vec<i32> = users.iter().filter_map(|u| u.updated_user_id).collect();
    let user_map = build_user_map(context, &[created_user_ids, updated_user_ids].concat()).await?;

    let user_dtos: Vec<UserDTO> = users
        .iter()
        .map(|user| {
            let created_user = match user.created_user_id {
                Some(id) => user_map.get(&id).cloned(),
                None => None,
            };
            let updated_user = match user.updated_user_id {
                Some(id) => user_map.get(&id).cloned(),
                None => None,
            };

            UserWithRelations {
                model: user.clone(),
                created_user,
                updated_user,
            }
            .into()
        })
        .collect();

    Ok(user_dtos)
}

pub async fn model_to_dto(context: &Context, user: &User) -> Result<UserDTO, ErrorDTO> {
    models_to_dtos(context, std::slice::from_ref(user))
        .await?
        .into_iter()
        .next()
        .ok_or_else(|| {
            ErrorDTO::new(
                StatusCode::INTERNAL_SERVER_ERROR,
                t!("user.convert_model_failed", locale = &context.locale).to_string(),
            )
        })
}

/// Everything an admin sees on one user: profile, storage and sign-in state.
pub async fn admin_dto(context: &Context, user: &User) -> Result<UserDTO, ErrorDTO> {
    let mut dto = model_to_dto(context, user).await?;
    let usage = upload_repository::usage_by_users(context, &[user.id], UploadKind::File.as_ref())
        .await
        .map_err(ErrorDTO::map_internal_error)?
        .remove(&user.id)
        .unwrap_or_default();
    dto.storage = Some(UserStorageDTO {
        file_count: usage.file_count,
        used_bytes: usage.used_bytes,
        shared_count: usage.shared_count,
        quota_bytes: upload_service::quota_for(user, UploadKind::File),
    });
    let passkeys = passkey_repository::find_by_user(context, user.id)
        .await
        .map_err(ErrorDTO::map_internal_error)?;
    let (_, session_count) = refresh_token_repository::search(
        context,
        &RefreshTokenSearchParams {
            user_id: Some(user.id),
            is_expired: Some(false),
            ..Default::default()
        },
    )
    .await
    .map_err(ErrorDTO::map_internal_error)?;
    dto.security = Some(UserSecurityDTO {
        passkey_count: passkeys.len(),
        session_count,
    });
    Ok(dto)
}

/// Stops an admin from locking themselves out of their own account.
pub fn ensure_not_self(context: &Context, user_id: i32, message_key: &str) -> Result<(), ErrorDTO> {
    if context.user.as_ref().map(|user| user.id) == Some(user_id) {
        return Err(ErrorDTO::new(
            StatusCode::BAD_REQUEST,
            t!(message_key, locale = &context.locale).to_string(),
        ));
    }
    Ok(())
}

// ------------------------------------------------
// Validation
// ------------------------------------------------

/// The stored form of an email, so `A@x.com` and `a@x.com` are one account.
pub fn normalize_email(email: &str) -> String {
    email.trim().to_lowercase()
}

/// Finds a user by email, falling back to the exact spelling for accounts saved before normalizing.
pub async fn find_by_email(context: &Context, email: &str) -> Result<Option<User>, ErrorDTO> {
    let normalized = normalize_email(email);
    if let Some(user) = user_repository::find_by_email(context, &normalized)
        .await
        .map_err(ErrorDTO::map_internal_error)?
    {
        return Ok(Some(user));
    }
    if normalized == email.trim() {
        return Ok(None);
    }
    user_repository::find_by_email(context, email.trim())
        .await
        .map_err(ErrorDTO::map_internal_error)
}

pub async fn validate_unique_email(
    context: &Context,
    email: &str,
    exclude_id: Option<i32>,
) -> Result<(), ErrorDTO> {
    let existing_user = find_by_email(context, email).await?;

    if let Some(existing_user) = existing_user
        && (exclude_id.is_none() || Some(existing_user.id) != exclude_id)
    {
        return Err(ErrorDTO::new(
            StatusCode::CONFLICT,
            t!("user.email_already_in_use", locale = &context.locale).to_string(),
        ));
    }

    Ok(())
}

pub fn validate_email_format(email: &str, locale: &str) -> Result<(), ErrorDTO> {
    if email.trim().is_empty() {
        return Err(ErrorDTO::new(
            StatusCode::BAD_REQUEST,
            t!("user.validation.email_required", locale = locale).to_string(),
        ));
    }

    let email_regex = Regex::new(r"^[a-zA-Z0-9._%+-]+@[a-zA-Z0-9.-]+\.[a-zA-Z]{2,}$")
        .map_err(ErrorDTO::map_internal_error)?;
    if !email_regex.is_match(email) {
        return Err(ErrorDTO::new(
            StatusCode::BAD_REQUEST,
            t!("user.validation.email_invalid_format", locale = locale).to_string(),
        ));
    }

    Ok(())
}

pub fn validate_password(password: &str, locale: &str) -> Result<(), ErrorDTO> {
    if password.trim().is_empty() {
        return Err(ErrorDTO::new(
            StatusCode::BAD_REQUEST,
            t!("user.validation.password_required", locale = locale).to_string(),
        ));
    }

    Ok(())
}

/// Strips spaces, dashes, dots and brackets, then requires E.164 (`+` and 7-15 digits); empty means none.
pub fn normalize_phone(phone: Option<&str>, locale: &str) -> Result<Option<String>, ErrorDTO> {
    let phone: String = phone
        .unwrap_or_default()
        .chars()
        .filter(|c| !matches!(c, ' ' | '-' | '.' | '(' | ')'))
        .collect();
    if phone.is_empty() {
        return Ok(None);
    }
    let digits = phone.strip_prefix('+').unwrap_or_default();
    if !(7..=15).contains(&digits.len())
        || !digits.chars().all(|c| c.is_ascii_digit())
        || digits.starts_with('0')
    {
        return Err(ErrorDTO::new(
            StatusCode::BAD_REQUEST,
            t!("user.validation.phone_invalid", locale = locale).to_string(),
        ));
    }
    Ok(Some(phone))
}

pub fn validate_role(role: &str, locale: &str) -> Result<(), ErrorDTO> {
    if ROLES.contains(&role) {
        return Ok(());
    }
    Err(ErrorDTO::new(
        StatusCode::BAD_REQUEST,
        t!("user.validation.role_invalid", locale = locale).to_string(),
    ))
}

/// Admins skip email verification; everyone else needs it to store files.
/// Deletes a user with their sessions, reset codes, player state, uploads and stored files.
pub async fn delete_user(context: &Context, user_id: i32) -> Result<(), ErrorDTO> {
    refresh_token_repository::delete_by_user_id(context, user_id)
        .await
        .map_err(ErrorDTO::map_internal_error)?;
    password_reset_repository::delete_by_user_id(context, user_id)
        .await
        .map_err(ErrorDTO::map_internal_error)?;
    email_verify_code_repository::delete_by_user_id(context, user_id)
        .await
        .map_err(ErrorDTO::map_internal_error)?;
    passkey_repository::delete_by_user_id(context, user_id)
        .await
        .map_err(ErrorDTO::map_internal_error)?;
    crate::service::playlist_service::delete_by_user(context, user_id).await?;
    player_state_repository::delete_by_user_id(context, user_id)
        .await
        .map_err(ErrorDTO::map_internal_error)?;
    crate::service::drive_service::disconnect(context, user_id)
        .await
        .map_err(ErrorDTO::map_internal_error)?;
    let uploads = upload_repository::find_by_user(context, user_id)
        .await
        .map_err(ErrorDTO::map_internal_error)?;
    let object_keys: Vec<String> = uploads
        .iter()
        .map(|upload| upload.object_key.clone())
        .collect();
    upload_repository::delete_by_object_keys(context, &object_keys)
        .await
        .map_err(ErrorDTO::map_internal_error)?;
    let folder_ids: Vec<i32> = folder_repository::find_by_user(context, user_id)
        .await
        .map_err(ErrorDTO::map_internal_error)?
        .into_iter()
        .map(|folder| folder.id)
        .collect();
    folder_repository::delete_by_ids(context, &folder_ids)
        .await
        .map_err(ErrorDTO::map_internal_error)?;
    user_repository::delete_by_id(context, user_id)
        .await
        .map_err(ErrorDTO::map_internal_error)?;

    if let Some(storage) = &context.storage {
        let keys = uploads
            .into_iter()
            .flat_map(|upload| std::iter::once(upload.object_key).chain(upload.thumbnail_key));
        storage.delete_many(keys).await;
    }
    Ok(())
}

/// Stores a fresh 6-digit code for the user, dropping any earlier one.
async fn replace_verify_code(context: &Context, user_id: i32) -> Result<String, ErrorDTO> {
    use rand::RngExt;
    let code = format!("{:06}", rand::rng().random_range(0..1000000));
    email_verify_code_repository::delete_by_user_id(context, user_id)
        .await
        .map_err(ErrorDTO::map_internal_error)?;
    let expires_at = chrono::Utc::now() + chrono::Duration::hours(EMAIL_VERIFY_EXPIRES_HOURS);
    email_verify_code_repository::create(
        context,
        EmailVerifyCode {
            user_id,
            code: code.clone(),
            expires_at: expires_at.to_rfc3339(),
            ..Default::default()
        },
    )
    .await
    .map_err(ErrorDTO::map_internal_error)?;
    Ok(code)
}

/// Marks the email confirmed, drops the pending code and sends the welcome email.
pub async fn confirm_email(context: &Context, mut user: User) -> Result<User, ErrorDTO> {
    user.email_verified_at = Some(chrono::Utc::now().to_rfc3339());
    let user = user_repository::update(context, user)
        .await
        .map_err(ErrorDTO::map_internal_error)?;
    email_verify_code_repository::delete_by_user_id(context, user.id)
        .await
        .map_err(ErrorDTO::map_internal_error)?;
    queue_welcome_email(context, user.id).await;
    Ok(user)
}

/// Queues the welcome email; a broker hiccup must not fail the caller.
pub async fn queue_welcome_email(context: &Context, user_id: i32) {
    let Some(producer) = &context.producer else {
        tracing::warn!("Message producer is not available. Skipping welcome email.");
        return;
    };
    let task = TaskType::ProcessUserRegistration {
        user_id,
        locale: context.locale.clone(),
    };
    if let Err(e) = publish_task(
        producer.as_ref().as_ref(),
        task,
        Some(MessageType::Emails.as_ref()),
    )
    .await
    {
        tracing::error!("Failed to publish welcome email task: {}", e);
    }
}

/// Seeded accounts start without a password, so only the email's owner can claim them.
pub fn has_password(user: &User) -> bool {
    !user.password.is_empty()
}

pub fn can_store_files(user: &User) -> bool {
    user.email_verified_at.is_some()
}

/// Emails a fresh sign-up code, also embedded in the confirmation link.
pub async fn send_verification_email(context: &Context, user: &User) -> Result<(), ErrorDTO> {
    let locale = context.locale.as_str();
    let setting = Setting::new();
    let code = replace_verify_code(context, user.id).await?;
    let query = form_urlencoded::Serializer::new(String::new())
        .append_pair("email", &user.email)
        .append_pair("code", &code)
        .finish();
    let link = format!(
        "{}/auth/verify-email?{query}",
        setting.app_url.trim_end_matches('/')
    );

    let message = EmailMessage {
        subject: t!("email.verify.subject", locale = locale).to_string(),
        greeting: greeting(locale, user.first_name.as_deref()),
        body: t!("email.verify.body", locale = locale).to_string(),
        code: Some(code),
        button: Some(t!("email.verify.button", locale = locale).to_string()),
        note: Some(
            t!(
                "email.verify.note",
                locale = locale,
                hours = EMAIL_VERIFY_EXPIRES_HOURS,
                link = link
            )
            .to_string(),
        ),
        link: Some(link),
        footer: t!("email.verify.footer", locale = locale).to_string(),
    };
    let html_body = render_email(locale, &message).map_err(|e| {
        tracing::error!("Failed to render verify email template: {e}");
        ErrorDTO::new(
            StatusCode::INTERNAL_SERVER_ERROR,
            t!("email.prepare_failed", locale = locale).to_string(),
        )
    })?;

    let producer = context.producer.as_ref().ok_or_else(|| {
        ErrorDTO::new(
            StatusCode::INTERNAL_SERVER_ERROR,
            t!("email.service_unavailable", locale = locale).to_string(),
        )
    })?;
    publish_task_with_priority(
        producer.as_ref().as_ref(),
        TaskType::SendEmail {
            to: user.email.clone(),
            subject: message.subject,
            text_body: None,
            html_body: Some(html_body),
        },
        TaskPriority::High,
        Some(MessageType::Emails.as_ref()),
    )
    .await
    .map_err(|e| {
        tracing::error!("Failed to publish verify email task: {e}");
        ErrorDTO::new(
            StatusCode::INTERNAL_SERVER_ERROR,
            t!("email.send_failed", locale = locale).to_string(),
        )
    })?;

    Ok(())
}
