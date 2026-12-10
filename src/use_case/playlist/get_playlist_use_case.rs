use axum::http::StatusCode;

use crate::{
    core::{
        context::Context,
        dto::{error_dto::ErrorDTO, response_dto::ResponseDTO},
    },
    dto::playlist_dto::PlaylistDTO,
    model::user::User,
    service::playlist_service,
};

pub async fn execute(
    context: &Context,
    user: &User,
    id: i32,
) -> Result<ResponseDTO<PlaylistDTO>, ErrorDTO> {
    let playlist = playlist_service::find_owned(context, user.id, id).await?;
    let count = playlist_service::track_ids(context, user.id, &playlist)
        .await?
        .len();
    Ok(ResponseDTO::new(
        StatusCode::OK,
        playlist_service::dto(context, playlist, count),
    ))
}
