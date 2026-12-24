use toasty::Model;
use uuid::Uuid;

#[derive(Debug, Model, Clone, Default)]
pub struct Upload {
    #[key]
    #[auto]
    pub id: Uuid,

    #[index]
    pub user_id: Uuid,

    pub kind: String,

    #[unique]
    pub object_key: String,

    /// `None` for files at the top level.
    #[index]
    pub folder_id: Option<Uuid>,

    pub name: Option<String>,
    pub thumbnail_key: Option<String>,
    /// Grid of small frames across a video, shown above the seek bar while seeking.
    pub storyboard_key: Option<String>,

    #[unique]
    pub share_token: Option<String>,

    pub content_type: String,
    pub size: i64,

    #[index]
    pub status: String,

    pub created_at: String,
}
