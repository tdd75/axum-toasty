use toasty::Model;
use uuid::Uuid;

/// An admin override of a value declared in `constant::SYSTEM_CONFIGS`; missing keys use the default.
#[derive(Debug, Model, Clone, Default)]
pub struct SystemConfig {
    #[key]
    #[auto]
    pub id: Uuid,

    /// Stable name, e.g. "export.concurrent_per_user".
    #[unique]
    pub key: String,

    /// JSON value, so numbers, booleans and strings share one column.
    pub value: String,

    pub updated_at: String,
}
