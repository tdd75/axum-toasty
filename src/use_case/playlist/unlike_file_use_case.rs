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
    file_id: i32,
) -> Result<ResponseDTO<()>, ErrorDTO> {
    let liked = playlist_service::ensure_liked(context, user.id).await?;
    playlist_item_repository::delete_uploads(context, liked.id, &[file_id])
        .await
        .map_err(ErrorDTO::map_internal_error)?;
    Ok(ResponseDTO::new(StatusCode::NO_CONTENT, ()))
}
