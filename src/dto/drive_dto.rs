use serde::{Deserialize, Serialize};
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

use crate::util::google::drive::DriveFile;

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct DriveItemDTO {
    pub id: String,
    pub name: String,
    pub is_folder: bool,
    /// Bytes; absent for folders.
    pub size: Option<i64>,
}

impl From<DriveFile> for DriveItemDTO {
    fn from(file: DriveFile) -> Self {
        let size = (!file.is_folder()).then(|| file.size_bytes());
        Self {
            is_folder: file.is_folder(),
            id: file.id,
            name: file.name,
            size,
        }
    }
}

#[derive(Debug, Serialize, ToSchema)]
pub struct DriveStatusDTO {
    /// Whether the server has Google credentials configured.
    pub available: bool,
    pub connected: bool,
    pub email: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum DriveDirection {
    /// Copy a Drive folder into the app.
    FromDrive,
    /// Copy an app folder to Drive.
    ToDrive,
}

/// Copies one folder, with everything inside it, into a folder on the other side.
#[derive(Debug, Deserialize, ToSchema)]
pub struct DriveTransferDTO {
    pub direction: DriveDirection,
    /// The Drive folder: the source for `from_drive`, the destination for `to_drive`; My Drive when absent.
    pub drive_folder_id: Option<String>,
    /// The app folder: the destination for `from_drive`, the source for `to_drive`; the top level when absent.
    pub folder_id: Option<Uuid>,
}

#[derive(Debug, Deserialize, IntoParams)]
pub struct DriveItemQuery {
    /// Folder to list; My Drive's top level when absent.
    pub parent_id: Option<String>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct DriveTransferTaskDTO {
    /// Subscribe to `/ws/v1/task/{task_id}/` for progress.
    pub task_id: String,
}

#[derive(Debug, Deserialize, IntoParams)]
pub struct DriveCallbackQuery {
    pub code: Option<String>,
    pub state: Option<String>,
}
