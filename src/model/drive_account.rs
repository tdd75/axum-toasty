use toasty::Model;
use uuid::Uuid;

/// A user's Google Drive connection.
#[derive(Debug, Model, Clone, Default)]
pub struct DriveAccount {
    #[key]
    #[auto]
    pub id: Uuid,

    #[unique]
    pub user_id: Uuid,

    pub email: String,

    /// Sealed with the app secret; never returned to clients.
    pub refresh_token: String,

    pub created_at: String,
}
