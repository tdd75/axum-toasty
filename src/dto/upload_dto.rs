use std::collections::HashMap;
use uuid::Uuid;

use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use crate::constant::UploadKind;

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct PresignUploadDTO {
    pub kind: UploadKind,
    pub content_type: String,
    pub size: u64,
    pub file_name: Option<String>,
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct PresignedUploadDTO {
    pub upload_id: Uuid,
    pub method: String,
    pub upload_url: String,
    pub headers: HashMap<String, String>,
    pub expires_in: u64,
}
