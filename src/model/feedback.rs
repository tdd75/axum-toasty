use toasty::Model;
use uuid::Uuid;

/// Bug report or suggestion submitted by a user.
#[derive(Debug, Model, Clone, Default)]
pub struct Feedback {
    #[key]
    #[auto]
    pub id: Uuid,

    #[index]
    pub user_id: Uuid,

    /// `bug`, `suggestion`, or `other`.
    #[index]
    pub kind: String,

    /// `open`, `in_progress`, `resolved`, or `closed`.
    #[index]
    pub status: String,

    pub title: String,
    pub message: String,
    pub page_url: String,
    pub user_agent: String,
    pub admin_note: String,
    pub created_at: String,
    pub updated_at: String,
}
