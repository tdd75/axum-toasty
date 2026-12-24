use crate::model::user::User;
use serde::{Deserialize, Serialize};
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct UserSimpleDTO {
    pub id: Uuid,
    pub email: String,
    pub first_name: Option<String>,
    pub last_name: Option<String>,
    pub display_name: String,
}

impl From<User> for UserSimpleDTO {
    fn from(model: User) -> Self {
        UserSimpleDTO {
            display_name: model.resolved_display_name(),
            id: model.id,
            email: model.email,
            first_name: model.first_name,
            last_name: model.last_name,
        }
    }
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct UserDTO {
    pub id: Uuid,
    pub email: String,
    pub first_name: Option<String>,
    pub last_name: Option<String>,
    pub display_name: String,
    pub phone: Option<String>,
    pub avatar: Option<String>,
    pub role: String,
    pub email_verified: bool,
    /// False while an admin has locked the account.
    pub active: bool,
    pub has_password: bool,
    pub google_linked: bool,
    /// Quota set for this user only; `null` means the default applies.
    pub storage_quota_bytes: Option<u64>,
    pub created_at: Option<String>,
    pub updated_at: Option<String>,
    pub created_user: Option<UserSimpleDTO>,
    pub updated_user: Option<UserSimpleDTO>,
    /// Only filled in admin responses.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub storage: Option<UserStorageDTO>,
    /// Only filled when an admin opens one user.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub security: Option<UserSecurityDTO>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct UserSecurityDTO {
    pub passkey_count: usize,
    /// Devices still signed in.
    pub session_count: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct UserStorageDTO {
    pub file_count: u64,
    pub used_bytes: u64,
    pub shared_count: u64,
    pub quota_bytes: Option<u64>,
}

pub struct UserWithRelations {
    pub model: User,
    pub created_user: Option<User>,
    pub updated_user: Option<User>,
}

impl From<UserWithRelations> for UserDTO {
    fn from(input: UserWithRelations) -> Self {
        UserDTO {
            display_name: input.model.resolved_display_name(),
            id: input.model.id,
            email: input.model.email,
            first_name: input.model.first_name,
            last_name: input.model.last_name,
            phone: input.model.phone,
            avatar: input.model.avatar,
            active: input.model.disabled_at.is_none(),
            has_password: !input.model.password.is_empty(),
            google_linked: input.model.google_linked_at.is_some(),
            storage_quota_bytes: input
                .model
                .storage_quota_bytes
                .map(|bytes| bytes.max(0) as u64),
            role: input.model.role,
            email_verified: input.model.email_verified_at.is_some(),
            created_at: input.model.created_at,
            updated_at: input.model.updated_at,
            created_user: input.created_user.map(UserSimpleDTO::from),
            updated_user: input.updated_user.map(UserSimpleDTO::from),
            storage: None,
            security: None,
        }
    }
}

#[derive(Debug, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct UserSearchParamsDTO {
    pub email: Option<String>,
    pub first_name: Option<String>,
    pub last_name: Option<String>,
    pub role: Option<String>,
    #[param(default = 1)]
    pub page: Option<u64>,
    #[param(default = 10)]
    pub page_size: Option<u64>,
    pub order_by: Option<String>,
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct UserListDTO {
    pub items: Vec<UserDTO>,
    pub count: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct UserCreateDTO {
    pub email: String,
    pub password: String,
    pub first_name: Option<String>,
    pub last_name: Option<String>,
    /// E.164, e.g. `+84912345678`.
    pub phone: Option<String>,
    /// `admin` or `user`; defaults to `user`.
    pub role: Option<String>,
}

/// Profile details only; role, password, status and quota have their own endpoints.
#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct UserUpdateDTO {
    pub email: Option<String>,
    pub first_name: Option<String>,
    pub last_name: Option<String>,
    pub phone: Option<String>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct UserPasswordDTO {
    pub password: String,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct UserStatusDTO {
    pub active: bool,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct UserEmailVerificationDTO {
    pub verified: bool,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct UserRoleDTO {
    /// `admin` or `user`.
    pub role: String,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct UserQuotaDTO {
    /// `null` returns the user to the default quota.
    pub quota_bytes: Option<u64>,
}

/// Proof for deleting your own account: the password, or the email for accounts without one.
#[derive(Debug, Deserialize, ToSchema)]
pub struct DeleteAccountDTO {
    pub confirmation: String,
}
