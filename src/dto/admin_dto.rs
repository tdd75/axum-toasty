use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct AdminStatsDTO {
    pub user_count: usize,
    pub admin_count: usize,
    pub file_count: u64,
    /// Includes uploads still in progress.
    pub used_bytes: u64,
    pub shared_count: u64,
}
