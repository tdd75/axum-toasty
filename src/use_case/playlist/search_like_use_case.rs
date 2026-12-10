use axum::http::StatusCode;

use crate::{
    core::{
        context::Context,
        dto::{error_dto::ErrorDTO, response_dto::ResponseDTO},
    },
    dto::playlist_dto::LikeListDTO,
    model::user::User,
    service::playlist_service,
};

/// Ids of every liked file, so the app can show hearts without asking per track.
pub async fn execute(context: &Context, user: &User) -> Result<ResponseDTO<LikeListDTO>, ErrorDTO> {
    let liked = playlist_service::ensure_liked(context, user.id).await?;
    let file_ids = playlist_service::track_ids(context, user.id, &liked).await?;
    Ok(ResponseDTO::new(StatusCode::OK, LikeListDTO { file_ids }))
}
