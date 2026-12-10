use axum::http::StatusCode;

use crate::{
    core::{
        context::Context,
        dto::{error_dto::ErrorDTO, response_dto::ResponseDTO},
    },
    model::user::User,
    service::playlist_service,
};

/// Adds the file to the user's liked playlist.
pub async fn execute(
    context: &Context,
    user: &User,
    file_id: i32,
) -> Result<ResponseDTO<()>, ErrorDTO> {
    let liked = playlist_service::ensure_liked(context, user.id).await?;
    playlist_service::add_tracks(context, user.id, &liked, &[file_id]).await?;
    Ok(ResponseDTO::new(StatusCode::NO_CONTENT, ()))
}
