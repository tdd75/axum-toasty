use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use crate::dto::file_dto::FileDTO;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum RepeatMode {
    #[default]
    Off,
    All,
    One,
}

impl RepeatMode {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Off => "off",
            Self::All => "all",
            Self::One => "one",
        }
    }

    pub fn parse(value: &str) -> Self {
        match value {
            "all" => Self::All,
            "one" => Self::One,
            _ => Self::Off,
        }
    }
}

/// The music player as the user left it. Volume stays per device and is not synced.
#[derive(Debug, Serialize, ToSchema)]
pub struct PlayerStateDTO {
    /// Tracks still available, in play order; deleted files drop out.
    pub queue: Vec<FileDTO>,
    /// Index into `queue`.
    pub current: usize,
    /// Seconds into the current track.
    pub position: f64,
    pub shuffle: bool,
    pub repeat: RepeatMode,
    /// `None` until the player is saved for the first time.
    pub updated_at: Option<String>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct PlayerStateUpdateDTO {
    /// File ids in play order.
    pub queue: Vec<i32>,
    pub current: usize,
    pub position: f64,
    pub shuffle: bool,
    pub repeat: RepeatMode,
}
