use toasty::Model;
use uuid::Uuid;

#[derive(Debug, Model, Clone, Default)]
pub struct Folder {
    #[key]
    #[auto]
    pub id: Uuid,

    #[index]
    pub user_id: Uuid,

    /// `None` for folders at the top level.
    #[index]
    pub parent_id: Option<Uuid>,

    pub name: String,

    /// Set while the folder is shared through `/api/v1/share/folder/{share_token}/`.
    #[unique]
    pub share_token: Option<String>,

    pub created_at: String,
}
