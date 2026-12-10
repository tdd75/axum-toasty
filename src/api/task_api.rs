#[allow(unused_imports)]
use axum::http::StatusCode;
use axum::{
    Extension,
    extract::{Path, Query},
};

use crate::{
    core::{
        context::Context,
        dto::{error_dto::ErrorDTO, response_dto::ResponseDTO},
    },
    dto::task_dto::{TaskProgressListDTO, TaskSearchParamsDTO},
    model::user::User,
    use_case::task::{cancel_task_use_case, search_task_progress_use_case},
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
    Extension(context): Extension<Context>,
    Query(params): Query<TaskSearchParamsDTO>,
) -> Result<ResponseDTO<TaskProgressListDTO>, ErrorDTO> {
    search_task_progress_use_case::execute(&context, &current_user, params).await
}

#[utoipa::path(
    delete,
    path = "/api/v1/task/{task_id}/",
    tags = ["Task"],
    security(("bearer_auth" = [])),
    params(("task_id" = String, Path)),
    responses((status = StatusCode::NO_CONTENT)),
)]
pub async fn cancel_task(
    Extension(current_user): Extension<User>,
    Extension(context): Extension<Context>,
    Path(task_id): Path<String>,
) -> Result<ResponseDTO<()>, ErrorDTO> {
    cancel_task_use_case::execute(&context, current_user.id, &task_id).await
}
