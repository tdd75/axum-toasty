use serde::{Deserialize, Serialize};
use utoipa::{IntoParams, ToSchema};

use crate::dto::file_dto::FileDTO;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum PlaylistKind {
    /// Every user has one; it holds the tracks they like and can't be renamed or deleted.
    Liked,
    Custom,
    /// A reading list of documents, kept apart from music playlists.
    Shelf,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct PlaylistDTO {
    pub id: i32,
    pub name: String,
    pub kind: PlaylistKind,
    pub track_count: usize,
    pub created_at: String,
    /// Shelves only, in the shelf list: the latest added documents, newest first, to show as covers.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub recent: Vec<FileDTO>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct PlaylistListDTO {
    /// The liked playlist first, then the user's own in the order they were made.
    pub items: Vec<PlaylistDTO>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct PlaylistSaveDTO {
    pub name: String,
    /// Only read when creating: `custom` (default) or `shelf`.
    #[serde(default)]
    pub kind: Option<PlaylistKind>,
}

#[derive(Debug, Deserialize, IntoParams, ToSchema)]
pub struct PlaylistSearchParamsDTO {
    /// `shelf` lists document shelves; otherwise the music playlists.
    pub kind: Option<PlaylistKind>,
}

#[derive(Debug, Deserialize, IntoParams, ToSchema)]
pub struct PlaylistTrackParamsDTO {
    #[param(default = 1)]
    pub page: Option<u64>,
    #[param(default = 50)]
    pub page_size: Option<u64>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct PlaylistTrackListDTO {
    /// In play order: liked tracks newest first, other playlists in the order tracks were added.
    pub items: Vec<FileDTO>,
    pub count: usize,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct PlaylistTrackAddDTO {
    /// Files already in the playlist are skipped.
    pub file_ids: Vec<i32>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct LikeListDTO {
    pub file_ids: Vec<i32>,
}
