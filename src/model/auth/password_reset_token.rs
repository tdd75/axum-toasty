use toasty::Model;
use uuid::Uuid;

#[derive(Debug, Model, Clone, Default)]
pub struct PasswordResetToken {
    #[key]
    #[auto]
    pub id: Uuid,

    #[index]
    pub user_id: Uuid,

    #[unique]
    pub token: String,

    pub retry_count: i32,

    pub expires_at: String,
    pub created_at: Option<String>,

    #[belongs_to(key = user_id, references = id)]
    pub user: toasty::Deferred<crate::model::user::User>,
}
