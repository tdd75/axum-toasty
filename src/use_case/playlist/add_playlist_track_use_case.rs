use axum::http::StatusCode;
use rust_i18n::t;

use crate::{
    constant::PLAYLIST_ADD_MAX,
    core::{
        context::Context,
        dto::{error_dto::ErrorDTO, response_dto::ResponseDTO},
    },
    dto::playlist_dto::{PlaylistDTO, PlaylistTrackAddDTO},
    model::user::User,
    service::playlist_service,
};

pub async fn execute(
    context: &Context,
    user: &User,
    id: i32,
    dto: PlaylistTrackAddDTO,
) -> Result<ResponseDTO<PlaylistDTO>, ErrorDTO> {
    if dto.file_ids.len() > PLAYLIST_ADD_MAX {
        return Err(ErrorDTO::new(
            StatusCode::BAD_REQUEST,
            t!(
                "playlist.too_many",
                locale = &context.locale,
                max = PLAYLIST_ADD_MAX
            )
            .to_string(),
        ));
    }
    let playlist = playlist_service::find_owned(context, user.id, id).await?;
    playlist_service::add_tracks(context, user.id, &playlist, &dto.file_ids).await?;
    let count = playlist_service::track_ids(context, user.id, &playlist)
        .await?
        .len();
    Ok(ResponseDTO::new(
        StatusCode::OK,
        playlist_service::dto(context, playlist, count),
    ))
}
