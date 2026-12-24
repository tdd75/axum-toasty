use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::model::user::User;

#[derive(Debug, Deserialize, ToSchema)]
pub struct LoginDTO {
    pub email: String,
    pub password: String,
    /// Keeps the session after the browser closes; defaults to true.
    #[serde(default = "remember_default")]
    pub remember: bool,
}

fn remember_default() -> bool {
    true
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct RegisterDTO {
    pub email: String,
    pub password: String,
    pub first_name: Option<String>,
    pub last_name: Option<String>,
    pub phone: Option<String>,
}

#[derive(Debug, Serialize, ToSchema, Clone)]
pub struct TokenPairDTO {
    pub access: String,
    pub refresh: String,
}

#[derive(Debug, Deserialize, ToSchema, Default)]
pub struct RefreshTokenDTO {
    pub refresh_token: Option<String>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct ChangePasswordDTO {
    /// Not needed when the account has no password yet.
    #[serde(default)]
    pub old_password: String,
    pub new_password: String,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct ForgotPasswordDTO {
    pub email: String,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct VerifyEmailResultDTO {
    /// False when the account was already verified, so nothing signed in.
    pub signed_in: bool,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct VerifyEmailCodeDTO {
    pub email: String,
    pub code: String,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct ResendVerificationDTO {
    pub email: String,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct VerifyResetOtpDTO {
    pub email: String,
    pub otp: String,
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct ResetPasswordDTO {
    pub email: String,
    pub otp: String,
    pub new_password: String,
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct ProfileDTO {
    pub id: Uuid,
    pub email: String,
    pub first_name: Option<String>,
    pub last_name: Option<String>,
    pub display_name: String,
    pub phone: Option<String>,
    pub avatar: Option<String>,
    pub role: String,
    pub email_verified: bool,
    pub has_password: bool,
    pub google_linked: bool,
    pub created_at: Option<String>,
    pub updated_at: Option<String>,
}

impl From<User> for ProfileDTO {
    fn from(model: User) -> Self {
        let has_password = crate::service::user_service::has_password(&model);
        ProfileDTO {
            display_name: model.resolved_display_name(),
            id: model.id,
            email: model.email,
            first_name: model.first_name,
            last_name: model.last_name,
            phone: model.phone,
            avatar: model.avatar,
            role: model.role,
            email_verified: model.email_verified_at.is_some(),
            has_password,
            google_linked: model.google_linked_at.is_some(),
            created_at: model.created_at,
            updated_at: model.updated_at,
        }
    }
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct UpdateProfileDTO {
    pub first_name: Option<String>,
    pub last_name: Option<String>,
    /// Blank resets it to the full name or the email's local part.
    pub display_name: Option<String>,
    pub phone: Option<String>,
    /// Pending upload of kind `avatar`; `null` removes the avatar.
    pub avatar_upload_id: Option<Uuid>,
}
