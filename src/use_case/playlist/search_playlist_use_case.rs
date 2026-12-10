use axum::http::StatusCode;

use crate::{
    constant::{SHELF_RECENT_MAX, UploadKind},
    core::{
        context::Context,
        dto::{error_dto::ErrorDTO, response_dto::ResponseDTO},
    },
    dto::{
        file_dto::FileDTO,
        playlist_dto::{PlaylistListDTO, PlaylistSearchParamsDTO},
    },
    model::user::User,
    repository::{playlist_item_repository, playlist_repository, upload_repository},
    service::{playlist_service, upload_service},
};

/// The user's music playlists, or their shelves, albums or collections, with how many files still exist.
pub async fn execute(
    context: &Context,
    user: &User,
    params: PlaylistSearchParamsDTO,
) -> Result<ResponseDTO<PlaylistListDTO>, ErrorDTO> {
    // One kind of library list, or else the music playlists.
    let library = params.kind.filter(|kind| kind.is_library());
    if library.is_none() {
        playlist_service::ensure_liked(context, user.id).await?;
    }
    let mut playlists: Vec<_> = playlist_repository::find_by_user(context, user.id)
        .await
        .map_err(ErrorDTO::map_internal_error)?
        .into_iter()
        .filter(|playlist| {
            let kind = playlist_service::kind_of(playlist);
            match library {
                Some(wanted) => kind == wanted,
                None => !kind.is_library(),
            }
        })
        .collect();
    playlists.sort_by_key(|playlist| (!playlist_service::is_liked(playlist), playlist.id));

    let ids: Vec<i32> = playlists.iter().map(|playlist| playlist.id).collect();
    let items = playlist_item_repository::find_by_playlists(context, &ids)
        .await
        .map_err(ErrorDTO::map_internal_error)?;
    let file_ids: Vec<i32> = items.iter().map(|item| item.upload_id).collect();
    let kept = playlist_service::existing(context, user.id, &file_ids).await?;

    let mut result = Vec::with_capacity(playlists.len());
    for playlist in playlists {
        let ids: Vec<i32> = items
            .iter()
            .filter(|item| item.playlist_id == playlist.id && kept.contains(&item.upload_id))
            .map(|item| item.upload_id)
            .collect();
        let recent: Vec<i32> = if library.is_some() {
            ids.iter().rev().take(SHELF_RECENT_MAX).copied().collect()
        } else {
            Vec::new()
        };
        let mut dto = playlist_service::dto(context, playlist, ids.len());
        dto.recent = recent_files(context, user.id, &recent).await?;
        result.push(dto);
    }
    Ok(ResponseDTO::new(
        StatusCode::OK,
        PlaylistListDTO { items: result },
    ))
}

async fn recent_files(
    context: &Context,
    user_id: i32,
    ids: &[i32],
) -> Result<Vec<FileDTO>, ErrorDTO> {
    if ids.is_empty() {
        return Ok(Vec::new());
    }
    let mut uploads =
        upload_repository::find_attached_by_ids(context, user_id, UploadKind::File.as_ref(), ids)
            .await
            .map_err(ErrorDTO::map_internal_error)?;
    uploads.sort_by_key(|upload| ids.iter().position(|id| *id == upload.id));
    let mut files = Vec::with_capacity(uploads.len());
    for upload in uploads {
        files.push(upload_service::file_dto(context, upload).await?);
    }
    Ok(files)
}
