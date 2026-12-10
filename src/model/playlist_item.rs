use toasty::Model;

/// One track in a playlist; items for deleted files are dropped the next time the playlist is read.
#[derive(Debug, Model, Clone, Default)]
pub struct PlaylistItem {
    #[key]
    #[auto]
    pub id: i32,

    #[index]
    pub playlist_id: i32,

    #[index]
    pub upload_id: i32,

    pub created_at: String,
}
