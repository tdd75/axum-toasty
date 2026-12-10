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
    dto::playlist_dto::{
        LikeListDTO, PlaylistDTO, PlaylistListDTO, PlaylistSaveDTO, PlaylistSearchParamsDTO,
        PlaylistTrackAddDTO, PlaylistTrackListDTO, PlaylistTrackParamsDTO,
    },
    model::user::User,
    use_case::playlist::{
        add_playlist_track_use_case, create_playlist_use_case, delete_playlist_use_case,
        get_playlist_use_case, like_file_use_case, remove_playlist_track_use_case,
        search_like_use_case, search_playlist_track_use_case, search_playlist_use_case,
        unlike_file_use_case, update_playlist_use_case,
    },
};

#[utoipa::path(
    get,
    path = "/api/v1/playlist/",
    tags = ["Playlist"],
    security(("bearer_auth" = [])),
    params(PlaylistSearchParamsDTO),
    responses((status = StatusCode::OK, body = PlaylistListDTO)),
)]
pub async fn search_playlist(
    Extension(current_user): Extension<User>,
    Extension(context): Extension<Context>,
    Query(params): Query<PlaylistSearchParamsDTO>,
) -> Result<ResponseDTO<PlaylistListDTO>, ErrorDTO> {
    search_playlist_use_case::execute(&context, &current_user, params).await
}

#[utoipa::path(
    post,
    path = "/api/v1/playlist/",
    tags = ["Playlist"],
    security(("bearer_auth" = [])),
    request_body(content = PlaylistSaveDTO),
    responses((status = StatusCode::CREATED, body = PlaylistDTO)),
)]
pub async fn create_playlist(
    Extension(current_user): Extension<User>,
    Extension(context): Extension<Context>,
    Json(dto): Json<PlaylistSaveDTO>,
) -> Result<ResponseDTO<PlaylistDTO>, ErrorDTO> {
    create_playlist_use_case::execute(&context, &current_user, dto).await
}

#[utoipa::path(
    get,
    path = "/api/v1/playlist/{id}/",
    tags = ["Playlist"],
    security(("bearer_auth" = [])),
    params(("id" = i32, Path)),
    responses((status = StatusCode::OK, body = PlaylistDTO)),
)]
pub async fn get_playlist(
    Extension(current_user): Extension<User>,
    Extension(context): Extension<Context>,
    Path(id): Path<i32>,
) -> Result<ResponseDTO<PlaylistDTO>, ErrorDTO> {
    get_playlist_use_case::execute(&context, &current_user, id).await
}

#[utoipa::path(
    put,
    path = "/api/v1/playlist/{id}/",
    tags = ["Playlist"],
    security(("bearer_auth" = [])),
    params(("id" = i32, Path)),
    request_body(content = PlaylistSaveDTO),
    responses((status = StatusCode::OK, body = PlaylistDTO)),
)]
pub async fn update_playlist(
    Extension(current_user): Extension<User>,
    Extension(context): Extension<Context>,
    Path(id): Path<i32>,
    Json(dto): Json<PlaylistSaveDTO>,
) -> Result<ResponseDTO<PlaylistDTO>, ErrorDTO> {
    update_playlist_use_case::execute(&context, &current_user, id, dto).await
}

#[utoipa::path(
    delete,
    path = "/api/v1/playlist/{id}/",
    tags = ["Playlist"],
    security(("bearer_auth" = [])),
    params(("id" = i32, Path)),
    responses((status = StatusCode::NO_CONTENT)),
)]
pub async fn delete_playlist(
    Extension(current_user): Extension<User>,
    Extension(context): Extension<Context>,
    Path(id): Path<i32>,
) -> Result<ResponseDTO<()>, ErrorDTO> {
    delete_playlist_use_case::execute(&context, &current_user, id).await
}

#[utoipa::path(
    get,
    path = "/api/v1/playlist/{id}/track/",
    tags = ["Playlist"],
    security(("bearer_auth" = [])),
    params(("id" = i32, Path), PlaylistTrackParamsDTO),
    responses((status = StatusCode::OK, body = PlaylistTrackListDTO)),
)]
pub async fn search_playlist_track(
    Extension(current_user): Extension<User>,
    Extension(context): Extension<Context>,
    Path(id): Path<i32>,
    Query(params): Query<PlaylistTrackParamsDTO>,
) -> Result<ResponseDTO<PlaylistTrackListDTO>, ErrorDTO> {
    search_playlist_track_use_case::execute(&context, &current_user, id, params).await
}

#[utoipa::path(
    post,
    path = "/api/v1/playlist/{id}/track/",
    tags = ["Playlist"],
    security(("bearer_auth" = [])),
    params(("id" = i32, Path)),
    request_body(content = PlaylistTrackAddDTO),
    responses((status = StatusCode::OK, body = PlaylistDTO)),
)]
pub async fn add_playlist_track(
    Extension(current_user): Extension<User>,
    Extension(context): Extension<Context>,
    Path(id): Path<i32>,
    Json(dto): Json<PlaylistTrackAddDTO>,
) -> Result<ResponseDTO<PlaylistDTO>, ErrorDTO> {
    add_playlist_track_use_case::execute(&context, &current_user, id, dto).await
}

#[utoipa::path(
    delete,
    path = "/api/v1/playlist/{id}/track/{file_id}/",
    tags = ["Playlist"],
    security(("bearer_auth" = [])),
    params(("id" = i32, Path), ("file_id" = i32, Path)),
    responses((status = StatusCode::NO_CONTENT)),
)]
pub async fn remove_playlist_track(
    Extension(current_user): Extension<User>,
    Extension(context): Extension<Context>,
    Path((id, file_id)): Path<(i32, i32)>,
) -> Result<ResponseDTO<()>, ErrorDTO> {
    remove_playlist_track_use_case::execute(&context, &current_user, id, file_id).await
}

#[utoipa::path(
    get,
    path = "/api/v1/like/",
    tags = ["Playlist"],
    security(("bearer_auth" = [])),
    responses((status = StatusCode::OK, body = LikeListDTO)),
)]
pub async fn search_like(
    Extension(current_user): Extension<User>,
    Extension(context): Extension<Context>,
) -> Result<ResponseDTO<LikeListDTO>, ErrorDTO> {
    search_like_use_case::execute(&context, &current_user).await
}

#[utoipa::path(
    put,
    path = "/api/v1/like/{file_id}/",
    tags = ["Playlist"],
    security(("bearer_auth" = [])),
    params(("file_id" = i32, Path)),
    responses((status = StatusCode::NO_CONTENT)),
)]
pub async fn like_file(
    Extension(current_user): Extension<User>,
    Extension(context): Extension<Context>,
    Path(file_id): Path<i32>,
) -> Result<ResponseDTO<()>, ErrorDTO> {
    like_file_use_case::execute(&context, &current_user, file_id).await
}

#[utoipa::path(
    delete,
    path = "/api/v1/like/{file_id}/",
    tags = ["Playlist"],
    security(("bearer_auth" = [])),
    params(("file_id" = i32, Path)),
    responses((status = StatusCode::NO_CONTENT)),
)]
pub async fn unlike_file(
    Extension(current_user): Extension<User>,
    Extension(context): Extension<Context>,
    Path(file_id): Path<i32>,
) -> Result<ResponseDTO<()>, ErrorDTO> {
    unlike_file_use_case::execute(&context, &current_user, file_id).await
}
