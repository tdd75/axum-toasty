use axum::http::StatusCode;

use crate::{
    core::{
        context::Context,
        dto::{error_dto::ErrorDTO, response_dto::ResponseDTO},
    },
    dto::playlist_dto::{PlaylistDTO, PlaylistKind, PlaylistSaveDTO},
    model::{playlist::Playlist, user::User},
    repository::playlist_repository,
    service::playlist_service,
};

pub async fn execute(
    context: &Context,
    user: &User,
    dto: PlaylistSaveDTO,
) -> Result<ResponseDTO<PlaylistDTO>, ErrorDTO> {
    let name = playlist_service::validate_name(context, &dto.name)?;
    let kind = match dto.kind {
        Some(PlaylistKind::Shelf) => PlaylistKind::Shelf,
        _ => PlaylistKind::Custom,
    };
    let playlist = playlist_repository::create(
        context,
        Playlist {
            user_id: user.id,
            name,
            kind: playlist_service::kind_value(kind).to_string(),
            created_at: chrono::Utc::now().to_rfc3339(),
            ..Default::default()
        },
    )
    .await
    .map_err(ErrorDTO::map_internal_error)?;
    Ok(ResponseDTO::new(
        StatusCode::CREATED,
        playlist_service::dto(context, playlist, 0),
    ))
}
