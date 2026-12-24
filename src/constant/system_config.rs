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
