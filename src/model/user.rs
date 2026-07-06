use toasty::Model;

#[derive(Debug, Model, Clone, Default)]
pub struct User {
    #[key]
    #[auto]
    pub id: i32,

    #[unique]
    pub email: String,

    pub password: String,

    pub first_name: Option<String>,
    pub last_name: Option<String>,
    pub phone: Option<String>,
    pub avatar: Option<String>,

    pub created_at: Option<String>,
    pub updated_at: Option<String>,

    pub created_user_id: Option<i32>,
    pub updated_user_id: Option<i32>,

    pub role: String,

    pub email_verified_at: Option<String>,

    pub google_linked_at: Option<String>,

    /// Set while an admin has locked the account.
    pub disabled_at: Option<String>,

    /// Overrides the default file quota when set.
    pub storage_quota_bytes: Option<i64>,

    #[has_many(pair = user)]
    pub password_reset_tokens:
        toasty::Deferred<Vec<crate::model::password_reset_token::PasswordResetToken>>,

    #[has_many(pair = user)]
    pub refresh_tokens: toasty::Deferred<Vec<crate::model::refresh_token::RefreshToken>>,
}

pub fn test_default() -> User {
    User::default()
}
