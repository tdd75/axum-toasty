use toasty::Model;
use uuid::Uuid;

#[derive(Debug, Model, Clone, Default)]
pub struct EmailVerifyCode {
    #[key]
    #[auto]
    pub id: Uuid,

    #[unique]
    pub user_id: Uuid,

    pub code: String,
    pub retry_count: i32,
    pub expires_at: String,
}
