use axum::http::StatusCode;

use crate::{
    core::{
        context::Context,
        dto::{error_dto::ErrorDTO, response_dto::ResponseDTO},
    },
    dto::playlist_dto::{PlaylistDTO, PlaylistSaveDTO},
    model::user::User,
    repository::playlist_repository,
    service::playlist_service,
};

pub async fn execute(
    context: &Context,
    user: &User,
    id: i32,
    dto: PlaylistSaveDTO,
) -> Result<ResponseDTO<PlaylistDTO>, ErrorDTO> {
    let playlist = playlist_service::find_owned(context, user.id, id).await?;
    playlist_service::ensure_custom(context, &playlist)?;
    let name = playlist_service::validate_name(context, &dto.name)?;
    let count = playlist_service::track_ids(context, user.id, &playlist)
        .await?
        .len();
    let playlist = playlist_repository::update_name(context, playlist, name)
        .await
        .map_err(ErrorDTO::map_internal_error)?;
    Ok(ResponseDTO::new(
        StatusCode::OK,
        playlist_service::dto(context, playlist, count),
    ))
}
