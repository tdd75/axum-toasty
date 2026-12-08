use serde::{Deserialize, Serialize};
use utoipa::{IntoParams, ToSchema};

use crate::core::r#async::progress::TaskProgress;

#[derive(Debug, Deserialize, IntoParams, ToSchema)]
pub struct TaskSearchParamsDTO {
    /// Comma-separated task ids.
    pub ids: String,
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct TaskProgressListDTO {
    /// Latest progress of the caller's tasks that are still cached; unknown ids are left out.
    pub items: Vec<TaskProgress>,
}
