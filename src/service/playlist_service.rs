use std::collections::HashSet;

use axum::http::StatusCode;
use rust_i18n::t;

use crate::{
    constant::{
        PLAYLIST_KIND_ALBUM, PLAYLIST_KIND_COLLECTION, PLAYLIST_KIND_CUSTOM, PLAYLIST_KIND_LIKED,
        PLAYLIST_KIND_SHELF, PLAYLIST_NAME_MAX_CHARS, UploadKind,
    },
    core::{context::Context, dto::error_dto::ErrorDTO},
    dto::playlist_dto::{PlaylistDTO, PlaylistKind},
    model::playlist::Playlist,
    repository::{playlist_item_repository, playlist_repository, upload_repository},
};

/// The user's liked playlist, made the first time it is needed.
pub async fn ensure_liked(context: &Context, user_id: i32) -> Result<Playlist, ErrorDTO> {
    if let Some(playlist) = playlist_repository::find_liked(context, user_id)
        .await
        .map_err(ErrorDTO::map_internal_error)?
    {
        return Ok(playlist);
    }
    playlist_repository::create(
        context,
        Playlist {
            user_id,
            kind: PLAYLIST_KIND_LIKED.to_string(),
            created_at: chrono::Utc::now().to_rfc3339(),
            ..Default::default()
        },
    )
    .await
    .map_err(ErrorDTO::map_internal_error)
}

pub async fn find_owned(context: &Context, user_id: i32, id: i32) -> Result<Playlist, ErrorDTO> {
    playlist_repository::find_by_id(context, id)
        .await
        .map_err(ErrorDTO::map_internal_error)?
        .filter(|playlist| playlist.user_id == user_id)
        .ok_or_else(|| {
            ErrorDTO::new(
                StatusCode::NOT_FOUND,
                t!("playlist.not_found", locale = &context.locale).to_string(),
            )
        })
}

pub fn is_liked(playlist: &Playlist) -> bool {
    playlist.kind == PLAYLIST_KIND_LIKED
}

/// File ids of the playlist's tracks in play order, dropping items whose file is gone.
pub async fn track_ids(
    context: &Context,
    user_id: i32,
    playlist: &Playlist,
) -> Result<Vec<i32>, ErrorDTO> {
    let items = playlist_item_repository::find_by_playlists(context, &[playlist.id])
        .await
        .map_err(ErrorDTO::map_internal_error)?;
    let ids: Vec<i32> = items.iter().map(|item| item.upload_id).collect();
    let kept = existing(context, user_id, &ids).await?;
    let gone: Vec<i32> = ids
        .iter()
        .copied()
        .filter(|id| !kept.contains(id))
        .collect();
    playlist_item_repository::delete_uploads(context, playlist.id, &gone)
        .await
        .map_err(ErrorDTO::map_internal_error)?;

    let mut seen = HashSet::new();
    let mut ordered: Vec<i32> = ids
        .into_iter()
        .filter(|id| kept.contains(id) && seen.insert(*id))
        .collect();
    if is_liked(playlist) {
        ordered.reverse();
    }
    Ok(ordered)
}

/// Adds the user's files that are not in the playlist yet, keeping the given order.
pub async fn add_tracks(
    context: &Context,
    user_id: i32,
    playlist: &Playlist,
    file_ids: &[i32],
) -> Result<(), ErrorDTO> {
    let owned = existing(context, user_id, file_ids).await?;
    let mut present: HashSet<i32> = track_ids(context, user_id, playlist)
        .await?
        .into_iter()
        .collect();
    let new: Vec<i32> = file_ids
        .iter()
        .copied()
        .filter(|id| owned.contains(id) && present.insert(*id))
        .collect();
    playlist_item_repository::create_many(context, playlist.id, &new)
        .await
        .map_err(ErrorDTO::map_internal_error)
}

pub fn validate_name(context: &Context, name: &str) -> Result<String, ErrorDTO> {
    let name = name.trim();
    if name.is_empty() || name.chars().count() > PLAYLIST_NAME_MAX_CHARS {
        return Err(ErrorDTO::new(
            StatusCode::BAD_REQUEST,
            t!(
                "playlist.name_invalid",
                locale = &context.locale,
                max = PLAYLIST_NAME_MAX_CHARS
            )
            .to_string(),
        ));
    }
    Ok(name.to_string())
}

/// The liked playlist can't be renamed or deleted.
pub fn ensure_custom(context: &Context, playlist: &Playlist) -> Result<(), ErrorDTO> {
    if !is_liked(playlist) {
        return Ok(());
    }
    Err(ErrorDTO::new(
        StatusCode::BAD_REQUEST,
        t!("playlist.liked_locked", locale = &context.locale).to_string(),
    ))
}

pub fn kind_of(playlist: &Playlist) -> PlaylistKind {
    match playlist.kind.as_str() {
        PLAYLIST_KIND_LIKED => PlaylistKind::Liked,
        PLAYLIST_KIND_SHELF => PlaylistKind::Shelf,
        PLAYLIST_KIND_ALBUM => PlaylistKind::Album,
        PLAYLIST_KIND_COLLECTION => PlaylistKind::Collection,
        _ => PlaylistKind::Custom,
    }
}

pub fn kind_value(kind: PlaylistKind) -> &'static str {
    match kind {
        PlaylistKind::Liked => PLAYLIST_KIND_LIKED,
        PlaylistKind::Custom => PLAYLIST_KIND_CUSTOM,
        PlaylistKind::Shelf => PLAYLIST_KIND_SHELF,
        PlaylistKind::Album => PLAYLIST_KIND_ALBUM,
        PlaylistKind::Collection => PLAYLIST_KIND_COLLECTION,
    }
}

pub fn dto(context: &Context, playlist: Playlist, track_count: usize) -> PlaylistDTO {
    let liked = is_liked(&playlist);
    let kind = kind_of(&playlist);
    PlaylistDTO {
        id: playlist.id,
        name: if liked {
            t!("playlist.liked", locale = &context.locale).to_string()
        } else {
            playlist.name
        },
        kind,
        track_count,
        created_at: playlist.created_at,
        recent: Vec::new(),
    }
}

pub async fn delete_by_user(context: &Context, user_id: i32) -> Result<(), ErrorDTO> {
    let ids: Vec<i32> = playlist_repository::find_by_user(context, user_id)
        .await
        .map_err(ErrorDTO::map_internal_error)?
        .into_iter()
        .map(|playlist| playlist.id)
        .collect();
    playlist_item_repository::delete_by_playlists(context, &ids)
        .await
        .map_err(ErrorDTO::map_internal_error)?;
    playlist_repository::delete_by_ids(context, &ids)
        .await
        .map_err(ErrorDTO::map_internal_error)
}

/// Which of the ids are files the user still has.
pub async fn existing(
    context: &Context,
    user_id: i32,
    ids: &[i32],
) -> Result<HashSet<i32>, ErrorDTO> {
    if ids.is_empty() {
        return Ok(HashSet::new());
    }
    Ok(
        upload_repository::find_attached_by_ids(context, user_id, UploadKind::File.as_ref(), ids)
            .await
            .map_err(ErrorDTO::map_internal_error)?
            .into_iter()
            .map(|upload| upload.id)
            .collect(),
    )
}
