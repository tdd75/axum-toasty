use serde::{Deserialize, Serialize};
use utoipa::{IntoParams, ToSchema};

use crate::model::folder::Folder;

#[derive(Debug, Deserialize, IntoParams, ToSchema)]
pub struct FolderSearchParamsDTO {
    /// Lists this folder's subfolders; the top level when absent.
    pub parent_id: Option<i32>,
    /// Case-insensitive part of the name, matched across every folder instead.
    pub name: Option<String>,
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct FolderCreateDTO {
    pub name: String,
    pub parent_id: Option<i32>,
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct FolderUpdateDTO {
    pub name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct FolderRefDTO {
    pub id: i32,
    pub name: String,
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct FolderDTO {
    pub id: i32,
    pub name: String,
    pub parent_id: Option<i32>,
    pub created_at: String,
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
            path: None,
            size: None,
        }
    }
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct FolderListDTO {
    pub items: Vec<FolderDTO>,
}
