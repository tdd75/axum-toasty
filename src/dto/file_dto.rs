use serde::{Deserialize, Serialize};
use utoipa::{IntoParams, ToSchema};

use crate::model::upload::Upload;

#[derive(Debug, Deserialize, IntoParams, ToSchema)]
pub struct FileSearchParamsDTO {
    #[param(default = 1)]
    pub page: Option<u64>,
    #[param(default = 10)]
    pub page_size: Option<u64>,
    /// One of `name`, `size`, `created_at`; prefix `-` for descending. Newest first by default.
    pub order_by: Option<String>,
    /// Lists this folder's files; the top level when absent. Ignored while searching by `name`, `ext` or `media`.
    pub folder_id: Option<i32>,
    /// Case-insensitive part of the file name, matched across every folder.
    pub name: Option<String>,
    /// File extensions such as `pdf` or `pdf,epub`, matched case-insensitively across every folder.
    pub ext: Option<String>,
    /// Only audio, video, image or document files, across every folder.
    pub media: Option<MediaKind>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum MediaKind {
    Audio,
    Video,
    Image,
    Document,
}

impl MediaKind {
    pub fn content_type_prefixes(self) -> &'static [&'static str] {
        match self {
            Self::Audio => &["audio/"],
            Self::Video => &["video/"],
            Self::Image => &["image/"],
            Self::Document => &[
                "application/pdf",
                "application/epub+zip",
                "application/rtf",
                "application/msword",
                "application/vnd.ms-",
                "application/vnd.openxmlformats-officedocument.",
                "application/vnd.oasis.opendocument.",
                "text/",
            ],
        }
    }
}

/// Exactly one of the two: a picture uploaded with `kind: "cover"`, or an image already in the library.
#[derive(Debug, Deserialize, ToSchema)]
pub struct FileCoverDTO {
    pub upload_id: Option<i32>,
    pub file_id: Option<i32>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum CoverScope {
    /// Every song.
    All,
    /// Songs without a cover yet.
    Missing,
    /// Only the songs in `file_ids`.
    Selected,
}

/// Finds covers for songs from their embedded artwork or, failing that, an online search by title and artist.
#[derive(Debug, Deserialize, ToSchema)]
pub struct FileCoverFindDTO {
    pub scope: CoverScope,
    #[serde(default)]
    pub file_ids: Vec<i32>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct FileCoverFindTaskDTO {
    /// Subscribe to `/ws/v1/task/{task_id}/` for progress.
    pub task_id: String,
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct FileCreateDTO {
    /// Id returned by `POST /api/v1/upload/presign/` with `kind: "file"`.
    pub upload_id: i32,
    /// Folder to put the file in; the top level when absent.
    pub folder_id: Option<i32>,
    /// What to do when the folder already has a file with this name; duplicates are kept as-is when absent.
    pub on_conflict: Option<FileConflictPolicy>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum FileConflictPolicy {
    /// Deletes the existing files with the same name.
    Replace,
    /// Renames the new file to `name (1).ext`, `name (2).ext`, ...
    KeepBoth,
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct FileConflictCheckDTO {
    /// Folder to look in; the top level when absent.
    pub folder_id: Option<i32>,
    pub names: Vec<String>,
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct FileConflictDTO {
    /// The given names that already exist in the folder.
    pub names: Vec<String>,
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct FileUpdateDTO {
    pub name: String,
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct FileMoveDTO {
    #[serde(default)]
    pub file_ids: Vec<i32>,
    #[serde(default)]
    pub folder_ids: Vec<i32>,
    /// Destination folder; the top level when absent.
    pub target_id: Option<i32>,
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct FileDTO {
    pub id: i32,
    pub name: String,
    pub folder_id: Option<i32>,
    pub content_type: String,
    pub size: i64,
    pub created_at: String,
    /// Short-lived inline link for previews.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub preview_url: Option<String>,
    /// Small image preview, present once generated for images.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub thumbnail_url: Option<String>,
    /// Present while the file is shared through `/api/v1/share/{share_token}/`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub share_token: Option<String>,
    /// Short-lived link, only returned when reading a single file.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub download_url: Option<String>,
}

impl From<Upload> for FileDTO {
    fn from(upload: Upload) -> Self {
        Self {
            id: upload.id,
            name: upload.name.unwrap_or_default(),
            folder_id: upload.folder_id,
            content_type: upload.content_type,
            size: upload.size,
            created_at: upload.created_at,
            share_token: upload.share_token,
            preview_url: None,
            thumbnail_url: None,
            download_url: None,
        }
    }
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct FileListDTO {
    pub items: Vec<FileDTO>,
    pub count: usize,
    /// Bytes stored by the user, including uploads in progress.
    pub used_bytes: u64,
    /// Extensions of the user's files, most common first.
    pub extensions: Vec<String>,
    pub quota_bytes: Option<u64>,
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct FileExportDTO {
    #[serde(default)]
    pub ids: Vec<i32>,
    /// Folders to include with everything inside them.
    #[serde(default)]
    pub folder_ids: Vec<i32>,
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct FileExportTaskDTO {
    /// Subscribe to `/ws/v1/task/{task_id}/` for progress.
    pub task_id: String,
    /// Name of the zip the download link saves as.
    pub name: String,
}
