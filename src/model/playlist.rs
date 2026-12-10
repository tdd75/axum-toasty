use toasty::Model;

/// A user's own list of tracks; each user also has one `liked` playlist for the tracks they like.
#[derive(Debug, Model, Clone, Default)]
pub struct Playlist {
    #[key]
    #[auto]
    pub id: i32,

    #[index]
    pub user_id: i32,

    /// Empty for the liked playlist, which is named by the app in the user's language.
    pub name: String,
    /// "liked" or "custom".
    pub kind: String,

    pub created_at: String,
}
