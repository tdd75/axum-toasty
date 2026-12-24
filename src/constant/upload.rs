use serde::{Deserialize, Serialize};
use strum::AsRefStr;
use utoipa::ToSchema;

pub const UPLOAD_URL_EXPIRES_SECS: u64 = 600;
pub const UPLOAD_STATUS_PENDING: &str = "pending";
pub const UPLOAD_STATUS_ATTACHED: &str = "attached";
/// An export zip queued or being built.
pub const UPLOAD_STATUS_EXPORTING: &str = "exporting";
pub const UPLOAD_STATUS_CANCELLED: &str = "cancelled";
pub const UPLOAD_KIND_EXPORT: &str = "export";
/// Preview and thumbnail links in file lists; download links use `download.url_expires_minutes`.
pub const PREVIEW_URL_EXPIRES_SECS: u64 = 3600;

const IMAGE_TYPES: &[(&str, &str)] = &[
    ("image/jpeg", "jpg"),
    ("image/png", "png"),
    ("image/webp", "webp"),
    ("image/gif", "gif"),
];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema, AsRefStr)]
#[serde(rename_all = "snake_case")]
#[strum(serialize_all = "snake_case")]
pub enum UploadKind {
    Avatar,
    File,
}

pub struct UploadRule {
    /// Accepted content types with the file extension used for stored keys; `None` accepts any type.
    pub content_types: Option<&'static [(&'static str, &'static str)]>,
    pub max_bytes: u64,
    /// Total bytes one user may keep for this kind; `None` means unlimited.
    pub quota_bytes: Option<u64>,
}

impl UploadKind {
    pub fn rule(self) -> UploadRule {
        match self {
            UploadKind::Avatar => UploadRule {
                content_types: Some(IMAGE_TYPES),
                max_bytes: 5 * 1024 * 1024,
                quota_bytes: None,
            },
            UploadKind::File => UploadRule {
                content_types: None,
                // Largest object a single presigned PUT can create on S3/R2.
                max_bytes: 5 * 1024 * 1024 * 1024,
                quota_bytes: Some(2 * 1024 * 1024 * 1024),
            },
        }
    }
}
