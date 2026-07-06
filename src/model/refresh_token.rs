use toasty::Model;

#[derive(Debug, Model, Clone, Default)]
pub struct RefreshToken {
    #[key]
    #[auto]
    pub id: i32,

    #[index]
    pub user_id: i32,

    #[unique]
    pub token: String,

    pub device_info: Option<String>,
    pub ip_address: Option<String>,

    pub expires_at: String,
    pub created_at: Option<String>,

    #[belongs_to(key = user_id, references = id)]
    pub user: toasty::Deferred<crate::model::user::User>,
}
