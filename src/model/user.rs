use toasty::Model;
use uuid::Uuid;

#[derive(Debug, Model, Clone, Default)]
pub struct User {
    #[key]
    #[auto]
    pub id: Uuid,

    #[unique]
    pub email: String,

    pub password: String,

    pub first_name: Option<String>,
    pub last_name: Option<String>,
    /// Falls back to the full name, then the email's local part, when unset.
    pub display_name: Option<String>,
    pub phone: Option<String>,
    pub avatar: Option<String>,

    pub created_at: Option<String>,
    pub updated_at: Option<String>,

    pub created_user_id: Option<Uuid>,
    pub updated_user_id: Option<Uuid>,

    pub role: String,

    pub email_verified_at: Option<String>,

    pub google_linked_at: Option<String>,

    /// Set while an admin has locked the account.
    pub disabled_at: Option<String>,

    /// Overrides the default file quota when set.
    pub storage_quota_bytes: Option<i64>,

    #[has_many(pair = user)]
    pub password_reset_tokens:
        toasty::Deferred<Vec<crate::model::auth::password_reset_token::PasswordResetToken>>,

    #[has_many(pair = user)]
    pub refresh_tokens: toasty::Deferred<Vec<crate::model::auth::refresh_token::RefreshToken>>,
}

impl User {
    /// The stored display name, else the full name, else the email's local part.
    pub fn resolved_display_name(&self) -> String {
        let set = |value: &Option<String>| {
            value
                .as_deref()
                .map(str::trim)
                .filter(|v| !v.is_empty())
                .map(str::to_string)
        };
        if let Some(name) = set(&self.display_name) {
            return name;
        }
        let full = [set(&self.first_name), set(&self.last_name)]
            .into_iter()
            .flatten()
            .collect::<Vec<_>>()
            .join(" ");
        if !full.is_empty() {
            return full;
        }
        self.email.split('@').next().unwrap_or_default().to_string()
    }
}

pub fn test_default() -> User {
    User::default()
}
