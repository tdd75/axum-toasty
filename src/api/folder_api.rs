#[allow(unused_imports)]
use axum::http::StatusCode;
use axum::{
    Extension, Json,
    extract::{Path, Query},
    response::Redirect,
};
use uuid::Uuid;

use crate::{
    core::{
        context::Context,
        dto::{error_dto::ErrorDTO, response_dto::ResponseDTO},
    },
    dto::folder_dto::{
        FolderCreateDTO, FolderDTO, FolderListDTO, FolderSearchParamsDTO, FolderUpdateDTO,
        SharedFolderDTO, SharedFolderParamsDTO,
    },
    model::user::User,
    use_case::folder::{
        create_folder_use_case, delete_folder_use_case, get_folder_use_case,
        get_shared_folder_use_case, open_shared_folder_file_use_case, search_folder_use_case,
        share_folder_use_case, unshare_folder_use_case, update_folder_use_case,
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
    params(("id" = Uuid, Path)),
    responses((status = StatusCode::OK, body = FolderDTO)),
)]
pub async fn get_folder(
    Extension(context): Extension<Context>,
    Path(id): Path<Uuid>,
) -> Result<ResponseDTO<FolderDTO>, ErrorDTO> {
    get_folder_use_case::execute(&context, id).await
}

#[utoipa::path(
    patch,
    path = "/api/v1/folder/{id}/",
    tags = ["Folder"],
    security(("bearer_auth" = [])),
    params(("id" = Uuid, Path)),
    request_body(content = FolderUpdateDTO),
    responses((status = StatusCode::OK, body = FolderDTO)),
)]
pub async fn update_folder(
    Extension(context): Extension<Context>,
    Path(id): Path<Uuid>,
    Json(dto): Json<FolderUpdateDTO>,
) -> Result<ResponseDTO<FolderDTO>, ErrorDTO> {
    update_folder_use_case::execute(&context, id, dto).await
}

#[utoipa::path(
    delete,
    path = "/api/v1/folder/{id}/",
    tags = ["Folder"],
    security(("bearer_auth" = [])),
    params(("id" = Uuid, Path)),
    responses((status = StatusCode::NO_CONTENT)),
)]
pub async fn delete_folder(
    Extension(context): Extension<Context>,
    Path(id): Path<Uuid>,
) -> Result<ResponseDTO<()>, ErrorDTO> {
    delete_folder_use_case::execute(&context, id).await
}

#[utoipa::path(
    post,
    path = "/api/v1/folder/{id}/share/",
    tags = ["Folder"],
    security(("bearer_auth" = [])),
    params(("id" = Uuid, Path)),
    responses((status = StatusCode::OK, body = FolderDTO)),
)]
pub async fn share_folder(
    Extension(context): Extension<Context>,
    Path(id): Path<Uuid>,
) -> Result<ResponseDTO<FolderDTO>, ErrorDTO> {
    share_folder_use_case::execute(&context, id).await
}

#[utoipa::path(
    delete,
    path = "/api/v1/folder/{id}/share/",
    tags = ["Folder"],
    security(("bearer_auth" = [])),
    params(("id" = Uuid, Path)),
    responses((status = StatusCode::NO_CONTENT)),
)]
pub async fn unshare_folder(
    Extension(context): Extension<Context>,
    Path(id): Path<Uuid>,
) -> Result<ResponseDTO<()>, ErrorDTO> {
    unshare_folder_use_case::execute(&context, id).await
}

#[utoipa::path(
    get,
    path = "/api/v1/share/folder/{token}/",
    tags = ["Folder"],
    params(("token" = String, Path), SharedFolderParamsDTO),
    responses((status = StatusCode::OK, body = SharedFolderDTO)),
)]
pub async fn get_shared_folder(
    Extension(context): Extension<Context>,
    Path(token): Path<String>,
    Query(params): Query<SharedFolderParamsDTO>,
) -> Result<ResponseDTO<SharedFolderDTO>, ErrorDTO> {
    get_shared_folder_use_case::execute(&context, &token, params).await
}

#[utoipa::path(
    get,
    path = "/api/v1/share/folder/{token}/file/{id}/",
    tags = ["Folder"],
    params(("token" = String, Path), ("id" = Uuid, Path)),
    responses((status = StatusCode::TEMPORARY_REDIRECT)),
)]
pub async fn open_shared_folder_file(
    Extension(context): Extension<Context>,
    Path((token, id)): Path<(String, Uuid)>,
) -> Result<Redirect, ErrorDTO> {
    open_shared_folder_file_use_case::execute(&context, &token, id)
        .await
        .map(|url| Redirect::temporary(&url))
}
