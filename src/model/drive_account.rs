use toasty::Model;

/// A user's Google Drive connection.
#[derive(Debug, Model, Clone, Default)]
pub struct DriveAccount {
    #[key]
    #[auto]
    pub id: i32,

    #[unique]
    pub user_id: i32,

    pub email: String,

    /// Sealed with the app secret; never returned to clients.
    pub refresh_token: String,

    pub created_at: String,
}
