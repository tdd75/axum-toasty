use serde::{Deserialize, Serialize};
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

use crate::{dto::file_dto::FileDTO, model::folder::Folder};

#[derive(Debug, Deserialize, IntoParams, ToSchema)]
pub struct FolderSearchParamsDTO {
    /// Lists this folder's subfolders; the top level when absent.
    pub parent_id: Option<Uuid>,
    /// Case-insensitive part of the name, matched across every folder instead.
    pub name: Option<String>,
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct FolderCreateDTO {
    pub name: String,
    pub parent_id: Option<Uuid>,
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct FolderUpdateDTO {
    pub name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct FolderRefDTO {
    pub id: Uuid,
    pub name: String,
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct FolderDTO {
    pub id: Uuid,
    pub name: String,
    pub parent_id: Option<Uuid>,
    pub created_at: String,
    /// Present while the folder is shared through `/api/v1/share/folder/{share_token}/`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub share_token: Option<String>,
    /// Ancestors from the top level down, only returned when reading a single folder.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub path: Option<Vec<FolderRefDTO>>,
    /// Bytes of every file inside, nested folders included; only returned when listing.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub size: Option<u64>,
}

impl From<Folder> for FolderDTO {
    fn from(folder: Folder) -> Self {
        Self {
            id: folder.id,
            name: folder.name,
            parent_id: folder.parent_id,
            created_at: folder.created_at,
            share_token: folder.share_token,
            path: None,
            size: None,
        }
    }
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct FolderListDTO {
    pub items: Vec<FolderDTO>,
}

#[derive(Debug, Deserialize, IntoParams, ToSchema)]
pub struct SharedFolderParamsDTO {
    /// A folder inside the shared one; the shared folder itself when absent.
    pub folder_id: Option<Uuid>,
}

/// What anyone with the link sees of a shared folder.
#[derive(Debug, Serialize, ToSchema)]
pub struct SharedFolderDTO {
    pub id: Uuid,
    pub name: String,
    /// From the shared folder down to this one.
    pub path: Vec<FolderRefDTO>,
    pub folders: Vec<FolderRefDTO>,
    /// With preview links; `download_url` points at the share's download endpoint.
    pub files: Vec<FileDTO>,
}
