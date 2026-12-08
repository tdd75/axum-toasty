#[allow(unused_imports)]
use axum::http::StatusCode;
use axum::{Extension, extract::Query};

use crate::{
    core::dto::{error_dto::ErrorDTO, response_dto::ResponseDTO},
    dto::task_dto::{TaskProgressListDTO, TaskSearchParamsDTO},
    model::user::User,
    use_case::task::search_task_progress_use_case,
};

#[utoipa::path(
    get,
    path = "/api/v1/task/",
    tags = ["Task"],
    security(("bearer_auth" = [])),
    params(TaskSearchParamsDTO),
    responses((status = StatusCode::OK, body = TaskProgressListDTO)),
)]
pub async fn search_task_progress(
    Extension(current_user): Extension<User>,
    Query(params): Query<TaskSearchParamsDTO>,
) -> Result<ResponseDTO<TaskProgressListDTO>, ErrorDTO> {
    search_task_progress_use_case::execute(&current_user, params).await
}
