use toasty::Model;

/// Where a user left their music, so it resumes after a reload and on their other devices.
#[derive(Debug, Model, Clone, Default)]
pub struct PlayerState {
    #[key]
    #[auto]
    pub id: i32,

    #[unique]
    pub user_id: i32,

    /// JSON array of upload ids in play order.
    pub queue: String,
    pub current: i32,
    pub position_ms: i64,
    pub shuffle: bool,
    /// "off", "all" or "one".
    pub repeat: String,

    pub updated_at: String,
}
