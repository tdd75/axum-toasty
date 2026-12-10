use axum::http::StatusCode;

use crate::{
    constant::UploadKind,
    core::db::pagination::calculate_offset,
    core::{
        context::Context,
        dto::{error_dto::ErrorDTO, response_dto::ResponseDTO},
    },
    dto::playlist_dto::{PlaylistTrackListDTO, PlaylistTrackParamsDTO},
    model::user::User,
    repository::upload_repository,
    service::{playlist_service, upload_service},
};

pub async fn execute(
    context: &Context,
    user: &User,
    id: i32,
    params: PlaylistTrackParamsDTO,
) -> Result<ResponseDTO<PlaylistTrackListDTO>, ErrorDTO> {
    let playlist = playlist_service::find_owned(context, user.id, id).await?;
    let ids = playlist_service::track_ids(context, user.id, &playlist).await?;
    let page_size = params.page_size.unwrap_or(50) as usize;
    let offset = calculate_offset(params.page, page_size as u64) as usize;
    let page: Vec<i32> = ids.iter().skip(offset).take(page_size).copied().collect();

    let mut uploads =
        upload_repository::find_attached_by_ids(context, user.id, UploadKind::File.as_ref(), &page)
            .await
            .map_err(ErrorDTO::map_internal_error)?;
    uploads.sort_by_key(|upload| page.iter().position(|id| *id == upload.id));
    let mut items = Vec::with_capacity(uploads.len());
    for upload in uploads {
        items.push(upload_service::file_dto(context, upload).await?);
    }
    Ok(ResponseDTO::new(
        StatusCode::OK,
        PlaylistTrackListDTO {
            items,
            count: ids.len(),
        },
    ))
}
