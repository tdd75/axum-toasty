use serde::{Deserialize, Serialize};
use strum::AsRefStr;
use utoipa::ToSchema;

pub const UPLOAD_URL_EXPIRES_SECS: u64 = 600;
pub const UPLOAD_PENDING_TTL_HOURS: i64 = 24;
pub const UPLOAD_STATUS_PENDING: &str = "pending";
pub const UPLOAD_STATUS_ATTACHED: &str = "attached";
/// An export zip queued or being built; a user's exports run one at a time.
pub const UPLOAD_STATUS_EXPORTING: &str = "exporting";
/// Older unfinished exports are treated as dead and no longer hold the queue.
pub const EXPORT_RUNNING_MAX_MINUTES: i64 = 60;
pub const UPLOAD_STATUS_CANCELLED: &str = "cancelled";
pub const EXPORT_CONCURRENT_PER_USER: usize = 2;
pub const EXPORT_QUEUE_MAX: usize = 5;
pub const EXPORT_QUEUE_POLL_SECS: u64 = 3;
pub const UPLOAD_KIND_EXPORT: &str = "export";
pub const DOWNLOAD_URL_EXPIRES_SECS: u64 = 3600;
pub const THUMBNAIL_SIZE: u32 = 320;
pub const EXPORT_PART_BYTES: usize = 8 * 1024 * 1024;
pub const EXPORT_PREFETCH_CONCURRENCY: usize = 8;
pub const EXPORT_PREFETCH_MAX_BYTES: i64 = 8 * 1024 * 1024;
pub const THUMBNAIL_MAX_SOURCE_BYTES: i64 = 50 * 1024 * 1024;
pub const EMAIL_VERIFY_EXPIRES_HOURS: i64 = 24;

pub const ROLE_ADMIN: &str = "admin";
pub const ROLE_USER: &str = "user";
pub const ROLES: [&str; 2] = [ROLE_ADMIN, ROLE_USER];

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
