#[allow(unused_imports)]
use axum::http::StatusCode;
use axum::{
    Extension, Json,
    extract::{Path, Query},
    response::Redirect,
};

use crate::{
    core::{
        context::Context,
        dto::{error_dto::ErrorDTO, response_dto::ResponseDTO},
    },
    dto::file_dto::{
        FileConflictCheckDTO, FileConflictDTO, FileCoverDTO, FileCoverFindDTO,
        FileCoverFindTaskDTO, FileCreateDTO, FileDTO, FileExportDTO, FileExportTaskDTO,
        FileListDTO, FileMoveDTO, FileSearchParamsDTO, FileUpdateDTO,
    },
    model::user::User,
    use_case::file::{
        cancel_export_use_case, check_file_conflicts_use_case, create_file_use_case,
        delete_file_use_case, export_file_use_case, find_file_cover_use_case, get_file_use_case,
        move_file_use_case, open_shared_file_use_case, search_file_use_case, share_file_use_case,
        unshare_file_use_case, update_file_cover_use_case, update_file_use_case,
    },
};

#[utoipa::path(
    get,
    path = "/api/v1/file/",
    tags = ["File"],
    security(("bearer_auth" = [])),
    params(FileSearchParamsDTO),
    responses((status = StatusCode::OK, body = FileListDTO)),
)]
pub async fn search_file(
    Extension(current_user): Extension<User>,
    Extension(context): Extension<Context>,
    Query(dto): Query<FileSearchParamsDTO>,
) -> Result<ResponseDTO<FileListDTO>, ErrorDTO> {
    search_file_use_case::execute(&context, &current_user, dto).await
}

#[utoipa::path(
    post,
    path = "/api/v1/file/",
    tags = ["File"],
    security(("bearer_auth" = [])),
    request_body(content = FileCreateDTO),
    responses((status = StatusCode::CREATED, body = FileDTO)),
)]
pub async fn create_file(
    Extension(context): Extension<Context>,
    Json(dto): Json<FileCreateDTO>,
) -> Result<ResponseDTO<FileDTO>, ErrorDTO> {
    create_file_use_case::execute(&context, dto).await
}

#[utoipa::path(
    get,
    path = "/api/v1/file/{id}/",
    tags = ["File"],
    security(("bearer_auth" = [])),
    params(("id" = i32, Path)),
    responses((status = StatusCode::OK, body = FileDTO)),
)]
pub async fn get_file(
    Extension(context): Extension<Context>,
    Path(id): Path<i32>,
) -> Result<ResponseDTO<FileDTO>, ErrorDTO> {
    get_file_use_case::execute(&context, id).await
}

#[utoipa::path(
    patch,
    path = "/api/v1/file/{id}/",
    tags = ["File"],
    security(("bearer_auth" = [])),
    params(("id" = i32, Path)),
    request_body(content = FileUpdateDTO),
    responses((status = StatusCode::OK, body = FileDTO)),
)]
pub async fn update_file(
    Extension(context): Extension<Context>,
    Path(id): Path<i32>,
    Json(dto): Json<FileUpdateDTO>,
) -> Result<ResponseDTO<FileDTO>, ErrorDTO> {
    update_file_use_case::execute(&context, id, dto).await
}

#[utoipa::path(
    delete,
    path = "/api/v1/file/{id}/",
    tags = ["File"],
    security(("bearer_auth" = [])),
    params(("id" = i32, Path)),
    responses((status = StatusCode::NO_CONTENT)),
)]
pub async fn delete_file(
    Extension(context): Extension<Context>,
    Path(id): Path<i32>,
) -> Result<ResponseDTO<()>, ErrorDTO> {
    delete_file_use_case::execute(&context, id).await
}

#[utoipa::path(
    post,
    path = "/api/v1/file/export/",
    tags = ["File"],
    security(("bearer_auth" = [])),
    request_body(content = FileExportDTO),
    responses((status = StatusCode::ACCEPTED, body = FileExportTaskDTO)),
)]
pub async fn export_file(
    Extension(current_user): Extension<User>,
    Extension(context): Extension<Context>,
    Json(dto): Json<FileExportDTO>,
) -> Result<ResponseDTO<FileExportTaskDTO>, ErrorDTO> {
    export_file_use_case::execute(&context, current_user.id, dto).await
}

#[utoipa::path(
    delete,
    path = "/api/v1/file/export/{task_id}/",
    tags = ["File"],
    security(("bearer_auth" = [])),
    params(("task_id" = String, Path)),
    responses((status = StatusCode::NO_CONTENT)),
)]
pub async fn cancel_export(
    Extension(current_user): Extension<User>,
    Extension(context): Extension<Context>,
    Path(task_id): Path<String>,
) -> Result<ResponseDTO<()>, ErrorDTO> {
    cancel_export_use_case::execute(&context, current_user.id, &task_id).await
}

#[utoipa::path(
    post,
    path = "/api/v1/file/move/",
    tags = ["File"],
    security(("bearer_auth" = [])),
    request_body(content = FileMoveDTO),
    responses((status = StatusCode::NO_CONTENT)),
)]
pub async fn move_file(
    Extension(current_user): Extension<User>,
    Extension(context): Extension<Context>,
    Json(dto): Json<FileMoveDTO>,
) -> Result<ResponseDTO<()>, ErrorDTO> {
    move_file_use_case::execute(&context, current_user.id, dto).await
}

#[utoipa::path(
    post,
    path = "/api/v1/file/conflicts/",
    tags = ["File"],
    security(("bearer_auth" = [])),
    request_body(content = FileConflictCheckDTO),
    responses((status = StatusCode::OK, body = FileConflictDTO)),
)]
pub async fn check_file_conflicts(
    Extension(current_user): Extension<User>,
    Extension(context): Extension<Context>,
    Json(dto): Json<FileConflictCheckDTO>,
) -> Result<ResponseDTO<FileConflictDTO>, ErrorDTO> {
    check_file_conflicts_use_case::execute(&context, current_user.id, dto).await
}

#[utoipa::path(
    post,
    path = "/api/v1/file/{id}/share/",
    tags = ["File"],
    security(("bearer_auth" = [])),
    params(("id" = i32, Path)),
    responses((status = StatusCode::OK, body = FileDTO)),
)]
pub async fn share_file(
    Extension(context): Extension<Context>,
    Path(id): Path<i32>,
) -> Result<ResponseDTO<FileDTO>, ErrorDTO> {
    share_file_use_case::execute(&context, id).await
}

#[utoipa::path(
    delete,
    path = "/api/v1/file/{id}/share/",
    tags = ["File"],
    security(("bearer_auth" = [])),
    params(("id" = i32, Path)),
    responses((status = StatusCode::NO_CONTENT)),
)]
pub async fn unshare_file(
    Extension(context): Extension<Context>,
    Path(id): Path<i32>,
) -> Result<ResponseDTO<()>, ErrorDTO> {
    unshare_file_use_case::execute(&context, id).await
}

#[utoipa::path(
    get,
    path = "/api/v1/share/{token}/",
    tags = ["File"],
    params(("token" = String, Path)),
    responses((status = StatusCode::TEMPORARY_REDIRECT)),
)]
pub async fn open_shared_file(
    Extension(context): Extension<Context>,
    Path(token): Path<String>,
) -> Result<Redirect, ErrorDTO> {
    open_shared_file_use_case::execute(&context, &token)
        .await
        .map(|url| Redirect::temporary(&url))
}

#[utoipa::path(
    put,
    path = "/api/v1/file/{id}/cover/",
    tags = ["File"],
    security(("bearer_auth" = [])),
    params(("id" = i32, Path)),
    request_body(content = FileCoverDTO),
    responses((status = StatusCode::OK, body = FileDTO)),
)]
pub async fn update_file_cover(
    Extension(context): Extension<Context>,
    Path(id): Path<i32>,
    Json(dto): Json<FileCoverDTO>,
) -> Result<ResponseDTO<FileDTO>, ErrorDTO> {
    update_file_cover_use_case::execute(&context, id, dto).await
}

#[utoipa::path(
    post,
    path = "/api/v1/file/cover/find/",
    tags = ["File"],
    security(("bearer_auth" = [])),
    request_body(content = FileCoverFindDTO),
    responses((status = StatusCode::ACCEPTED, body = FileCoverFindTaskDTO)),
)]
pub async fn find_file_cover(
    Extension(current_user): Extension<User>,
    Extension(context): Extension<Context>,
    Json(dto): Json<FileCoverFindDTO>,
) -> Result<ResponseDTO<FileCoverFindTaskDTO>, ErrorDTO> {
    find_file_cover_use_case::execute(&context, current_user.id, dto).await
}
