use toasty::Model;

#[derive(Debug, Model, Clone, Default)]
pub struct Upload {
    #[key]
    #[auto]
    pub id: i32,

    #[index]
    pub user_id: i32,

    pub kind: String,

    #[unique]
    pub object_key: String,

    /// `None` for files at the top level.
    #[index]
    pub folder_id: Option<i32>,

    pub name: Option<String>,
    pub thumbnail_key: Option<String>,

    #[unique]
    pub share_token: Option<String>,

    pub content_type: String,
    pub size: i64,

    #[index]
    pub status: String,

    pub created_at: String,
}
