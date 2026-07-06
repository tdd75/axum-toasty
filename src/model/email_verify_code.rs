use toasty::Model;

#[derive(Debug, Model, Clone, Default)]
pub struct EmailVerifyCode {
    #[key]
    #[auto]
    pub id: i32,

    #[unique]
    pub user_id: i32,

    pub code: String,
    pub retry_count: i32,
    pub expires_at: String,
}
