#[allow(unused_imports)]
use axum::http::StatusCode;
use axum::{
    Extension, Json,
    extract::{Path, Query},
};

use crate::{
    core::{
        context::Context,
        dto::{error_dto::ErrorDTO, response_dto::ResponseDTO},
    },
    dto::folder_dto::{
        FolderCreateDTO, FolderDTO, FolderListDTO, FolderSearchParamsDTO, FolderUpdateDTO,
    },
    model::user::User,
    use_case::folder::{
        create_folder_use_case, delete_folder_use_case, get_folder_use_case,
        search_folder_use_case, update_folder_use_case,
    },
};

#[utoipa::path(
    get,
    path = "/api/v1/folder/",
    tags = ["Folder"],
    security(("bearer_auth" = [])),
    params(FolderSearchParamsDTO),
    responses((status = StatusCode::OK, body = FolderListDTO)),
)]
pub async fn search_folder(
    Extension(current_user): Extension<User>,
    Extension(context): Extension<Context>,
    Query(dto): Query<FolderSearchParamsDTO>,
) -> Result<ResponseDTO<FolderListDTO>, ErrorDTO> {
    search_folder_use_case::execute(&context, current_user.id, dto).await
}

#[utoipa::path(
    post,
    path = "/api/v1/folder/",
    tags = ["Folder"],
    security(("bearer_auth" = [])),
    request_body(content = FolderCreateDTO),
    responses((status = StatusCode::CREATED, body = FolderDTO)),
)]
pub async fn create_folder(
    Extension(current_user): Extension<User>,
    Extension(context): Extension<Context>,
    Json(dto): Json<FolderCreateDTO>,
) -> Result<ResponseDTO<FolderDTO>, ErrorDTO> {
    create_folder_use_case::execute(&context, current_user.id, dto).await
}

#[utoipa::path(
    get,
    path = "/api/v1/folder/{id}/",
    tags = ["Folder"],
    security(("bearer_auth" = [])),
    params(("id" = i32, Path)),
    responses((status = StatusCode::OK, body = FolderDTO)),
)]
pub async fn get_folder(
    Extension(context): Extension<Context>,
    Path(id): Path<i32>,
) -> Result<ResponseDTO<FolderDTO>, ErrorDTO> {
    get_folder_use_case::execute(&context, id).await
}

#[utoipa::path(
    patch,
    path = "/api/v1/folder/{id}/",
    tags = ["Folder"],
    security(("bearer_auth" = [])),
    params(("id" = i32, Path)),
    request_body(content = FolderUpdateDTO),
    responses((status = StatusCode::OK, body = FolderDTO)),
)]
pub async fn update_folder(
    Extension(context): Extension<Context>,
    Path(id): Path<i32>,
    Json(dto): Json<FolderUpdateDTO>,
) -> Result<ResponseDTO<FolderDTO>, ErrorDTO> {
    update_folder_use_case::execute(&context, id, dto).await
}

#[utoipa::path(
    delete,
    path = "/api/v1/folder/{id}/",
    tags = ["Folder"],
    security(("bearer_auth" = [])),
    params(("id" = i32, Path)),
    responses((status = StatusCode::NO_CONTENT)),
)]
pub async fn delete_folder(
    Extension(context): Extension<Context>,
    Path(id): Path<i32>,
) -> Result<ResponseDTO<()>, ErrorDTO> {
    delete_folder_use_case::execute(&context, id).await
}
