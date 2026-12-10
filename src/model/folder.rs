use toasty::Model;

#[derive(Debug, Model, Clone, Default)]
pub struct Folder {
    #[key]
    #[auto]
    pub id: i32,

    #[index]
    pub user_id: i32,

    /// `None` for folders at the top level.
    #[index]
    pub parent_id: Option<i32>,

    pub name: String,

    /// Set while the folder is shared through `/api/v1/share/folder/{share_token}/`.
    #[unique]
    pub share_token: Option<String>,

    pub created_at: String,
}
