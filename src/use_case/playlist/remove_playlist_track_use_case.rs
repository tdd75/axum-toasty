use axum::http::StatusCode;

use crate::{
    core::{
        context::Context,
        dto::{error_dto::ErrorDTO, response_dto::ResponseDTO},
    },
    model::user::User,
    repository::playlist_item_repository,
    service::playlist_service,
};

pub async fn execute(
    context: &Context,
    user: &User,
    id: i32,
    file_id: i32,
) -> Result<ResponseDTO<()>, ErrorDTO> {
    let playlist = playlist_service::find_owned(context, user.id, id).await?;
    playlist_item_repository::delete_uploads(context, playlist.id, &[file_id])
        .await
        .map_err(ErrorDTO::map_internal_error)?;
    Ok(ResponseDTO::new(StatusCode::NO_CONTENT, ()))
}
