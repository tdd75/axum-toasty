use crate::model::auth::password_reset_token::PasswordResetToken;
use crate::{
    config::setting::MessageType,
    core::{
        r#async::{TaskPriority, TaskType, publish_task_with_priority},
        context::Context,
        dto::{error_dto::ErrorDTO, response_dto::ResponseDTO},
        template::engine::{EmailMessage, greeting, render_email},
    },
    dto::auth_dto::ForgotPasswordDTO,
    model::user::User,
    repository::auth::password_reset_repository,
    service::{auth::verification_service, user_service},
};
use axum::http::{HeaderMap, StatusCode};
use chrono::Duration;
use rand::RngExt;
use rust_i18n::t;
use uuid::Uuid;

pub async fn execute(
    context: &Context,
    dto: ForgotPasswordDTO,
    headers: &HeaderMap,
) -> Result<ResponseDTO<()>, ErrorDTO> {
    verification_service::check_turnstile(context, headers, "forgot_password").await?;
    // Validate email format
    user_service::validate_email_format(&dto.email, &context.locale)?;

    // Find user by email
    // A stranger may have registered an unverified account, so it gets no reset code,
    // unless it has no password yet and the code is how its owner sets one.
    let user = user_service::find_by_email(context, &dto.email)
        .await?
        .filter(|user| user.email_verified_at.is_some() || !user_service::has_password(user));

    // If user doesn't exist, still return success to prevent email enumeration
    if user.is_none() {
        tracing::warn!(
            "Password reset requested for non-existent email: {}",
            dto.email
        );
        return Ok(ResponseDTO::new(StatusCode::NO_CONTENT, ()));
    }

    let user = user.unwrap();

    // Delete any existing reset tokens for this user
    password_reset_repository::delete_by_user_id(context, user.id)
        .await
        .map_err(ErrorDTO::map_internal_error)?;

    // Generate a secure 6-digit OTP
    let otp: String = {
        let mut rng = rand::rng();
        format!("{:06}", rng.random_range(0..1000000))
    };

    // Save OTP to database
    let expires_at =
        chrono::Utc::now() + Duration::minutes(crate::constant::RESET_OTP_EXPIRES_MINUTES);
    let reset_token = PasswordResetToken {
        id: Uuid::nil(),
        user_id: user.id,
        token: otp.clone(),
        retry_count: 0,
        expires_at: expires_at.to_rfc3339(),
        created_at: None,
        user: toasty::Deferred::default(),
    };
    password_reset_repository::create(context, reset_token)
        .await
        .map_err(ErrorDTO::map_internal_error)?;

    // Send password reset email
    send_forgot_password_email(context, &user, &otp).await?;

    tracing::info!("Password reset process completed for email: {}", dto.email);
    Ok(ResponseDTO::new(StatusCode::NO_CONTENT, ()))
}

async fn send_forgot_password_email(
    context: &Context,
    user: &User,
    otp: &str,
) -> Result<(), ErrorDTO> {
    let locale = context.locale.as_str();
    let message = EmailMessage {
        subject: t!("email.reset.subject", locale = locale).to_string(),
        greeting: greeting(locale, user.first_name.as_deref()),
        body: t!(
            "email.reset.body",
            locale = locale,
            minutes = crate::constant::RESET_OTP_EXPIRES_MINUTES
        )
        .to_string(),
        code: Some(otp.to_string()),
        footer: t!("email.reset.footer", locale = locale).to_string(),
        ..Default::default()
    };
    let html_body = render_email(locale, &message).map_err(|e| {
        tracing::error!("Failed to render password reset email: {}", e);
        ErrorDTO::new(
            StatusCode::INTERNAL_SERVER_ERROR,
            t!("email.prepare_failed", locale = locale).to_string(),
        )
    })?;

    let producer = context.producer.as_ref().ok_or_else(|| {
        tracing::error!("Message producer not available. Cannot send password reset email.");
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
        tracing::error!("Failed to publish password reset email task: {}", e);
        ErrorDTO::new(
            StatusCode::INTERNAL_SERVER_ERROR,
            t!("email.send_failed", locale = locale).to_string(),
        )
    })?;
    Ok(())
}
