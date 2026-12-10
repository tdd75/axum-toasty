use serde::{Deserialize, Serialize};
use strum::AsRefStr;
use utoipa::ToSchema;

pub const UPLOAD_URL_EXPIRES_SECS: u64 = 600;
pub const UPLOAD_STATUS_PENDING: &str = "pending";
pub const UPLOAD_STATUS_ATTACHED: &str = "attached";
/// An export zip queued or being built.
pub const UPLOAD_STATUS_EXPORTING: &str = "exporting";
/// Older unfinished exports are treated as dead and no longer hold the queue.
pub const EXPORT_RUNNING_MAX_MINUTES: i64 = 60;
pub const TASK_STATUS_LOOKUP_MAX: usize = 50;
pub const UPLOAD_STATUS_CANCELLED: &str = "cancelled";
pub const EXPORT_QUEUE_POLL_SECS: u64 = 3;
pub const UPLOAD_KIND_EXPORT: &str = "export";
/// Preview and thumbnail links in file lists; download links use `download.url_expires_minutes`.
pub const PREVIEW_URL_EXPIRES_SECS: u64 = 3600;
/// Longest music queue kept for resuming playback.
pub const PLAYER_QUEUE_MAX: usize = 500;
pub const PLAYLIST_KIND_LIKED: &str = "liked";
pub const PLAYLIST_KIND_CUSTOM: &str = "custom";
pub const PLAYLIST_KIND_SHELF: &str = "shelf";
pub const PLAYLIST_KIND_ALBUM: &str = "album";
pub const PLAYLIST_KIND_COLLECTION: &str = "collection";
pub const SHELF_RECENT_MAX: usize = 6;
pub const PLAYLIST_NAME_MAX_CHARS: usize = 100;
/// Most tracks added to a playlist in one request.
pub const PLAYLIST_ADD_MAX: usize = 500;
pub const THUMBNAIL_SIZE: u32 = 320;
pub const COVER_SIZE: u32 = 640;
pub const EXPORT_PART_BYTES: usize = 8 * 1024 * 1024;
pub const THUMBNAIL_MAX_SOURCE_BYTES: i64 = 50 * 1024 * 1024;
pub const EMAIL_VERIFY_EXPIRES_HOURS: i64 = 24;

/// A setting admins can change at runtime; its description lives under `config.<key>` in the locales.
pub struct SystemConfigDef {
    pub key: &'static str,
    pub default: i64,
    pub min: i64,
    pub max: i64,
}

pub const CONFIG_EXPORT_CONCURRENT_PER_USER: &str = "export.concurrent_per_user";
pub const CONFIG_EXPORT_QUEUE_MAX: &str = "export.queue_max";
pub const CONFIG_EXPORT_PREFETCH_CONCURRENCY: &str = "export.prefetch_concurrency";
pub const CONFIG_EXPORT_PREFETCH_MAX_MB: &str = "export.prefetch_max_mb";
pub const CONFIG_DOWNLOAD_URL_EXPIRES_MINUTES: &str = "download.url_expires_minutes";
pub const CONFIG_UPLOAD_PENDING_TTL_HOURS: &str = "upload.pending_ttl_hours";

pub const SYSTEM_CONFIGS: &[SystemConfigDef] = &[
    SystemConfigDef {
        key: CONFIG_EXPORT_CONCURRENT_PER_USER,
        default: 2,
        min: 1,
        max: 10,
    },
    SystemConfigDef {
        key: CONFIG_EXPORT_QUEUE_MAX,
        default: 5,
        min: 1,
        max: 50,
    },
    SystemConfigDef {
        key: CONFIG_EXPORT_PREFETCH_CONCURRENCY,
        default: 8,
        min: 1,
        max: 32,
    },
    SystemConfigDef {
        key: CONFIG_EXPORT_PREFETCH_MAX_MB,
        default: 8,
        min: 0,
        max: 64,
    },
    SystemConfigDef {
        key: CONFIG_DOWNLOAD_URL_EXPIRES_MINUTES,
        default: 60,
        min: 5,
        max: 7 * 24 * 60,
    },
    SystemConfigDef {
        key: CONFIG_UPLOAD_PENDING_TTL_HOURS,
        default: 24,
        min: 1,
        max: 24 * 30,
    },
];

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
    /// A picture turned into a track's cover, then dropped.
    Cover,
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
            UploadKind::Cover => UploadRule {
                content_types: Some(IMAGE_TYPES),
                max_bytes: 10 * 1024 * 1024,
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
