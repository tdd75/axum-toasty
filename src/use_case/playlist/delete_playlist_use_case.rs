use axum::http::StatusCode;

use crate::{
    core::{
        context::Context,
        dto::{error_dto::ErrorDTO, response_dto::ResponseDTO},
    },
    model::user::User,
    repository::{playlist_item_repository, playlist_repository},
    service::playlist_service,
};

pub async fn execute(context: &Context, user: &User, id: i32) -> Result<ResponseDTO<()>, ErrorDTO> {
    let playlist = playlist_service::find_owned(context, user.id, id).await?;
    playlist_service::ensure_custom(context, &playlist)?;
    playlist_item_repository::delete_by_playlists(context, &[playlist.id])
        .await
        .map_err(ErrorDTO::map_internal_error)?;
    playlist_repository::delete_by_ids(context, &[playlist.id])
        .await
        .map_err(ErrorDTO::map_internal_error)?;
    Ok(ResponseDTO::new(StatusCode::NO_CONTENT, ()))
}
