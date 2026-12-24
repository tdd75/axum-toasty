use toasty::Model;
use uuid::Uuid;

/// One signed-in device; its refresh tokens rotate but the session stays until signed out or expired.
#[derive(Debug, Model, Clone, Default)]
pub struct UserSession {
    #[key]
    #[auto]
    pub id: Uuid,

    #[index]
    pub user_id: Uuid,

    pub device_info: Option<String>,
    pub ip_address: Option<String>,
    pub city: Option<String>,
    /// ISO 3166-1 alpha-2 code.
    pub country: Option<String>,

    pub created_at: String,
    pub last_active_at: String,
    pub expires_at: String,
}
