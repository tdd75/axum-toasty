use toasty::Model;
use uuid::Uuid;

#[derive(Debug, Model, Clone, Default)]
pub struct RefreshToken {
    #[key]
    #[auto]
    pub id: Uuid,

    #[index]
    pub user_id: Uuid,

    #[unique]
    pub token: String,

    #[index]
    pub session_id: Option<Uuid>,

    pub device_info: Option<String>,
    pub ip_address: Option<String>,

    pub expires_at: String,
    pub created_at: Option<String>,

    #[belongs_to(key = user_id, references = id)]
    pub user: toasty::Deferred<crate::model::user::User>,
}
