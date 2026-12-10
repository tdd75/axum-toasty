use rand::seq::SliceRandom;

use crate::{
    constant::{PLAYER_QUEUE_MAX, UploadKind},
    core::{
        context::Context,
        db::ordering::SortOrder,
        dto::{error_dto::ErrorDTO, response_dto::ResponseDTO},
    },
    dto::player_dto::{PlayerPlayDTO, PlayerStateDTO, PlayerStateUpdateDTO},
    model::user::User,
    repository::upload_repository::{self, UploadOrderByField},
    service::playlist_service,
    use_case::player::{get_player_state_use_case, update_player_state_use_case},
};

/// Builds the queue from every matching track or a playlist, shuffled here so it covers all of them.
pub async fn execute(
    context: &Context,
    user: &User,
    dto: PlayerPlayDTO,
) -> Result<ResponseDTO<PlayerStateDTO>, ErrorDTO> {
    let mut ids = match dto.playlist_id {
        Some(playlist_id) => {
            let playlist = playlist_service::find_owned(context, user.id, playlist_id).await?;
            playlist_service::track_ids(context, user.id, &playlist).await?
        }
        None => library_ids(context, user, &dto).await?,
    };
    let picked = dto
        .file_id
        .and_then(|id| ids.iter().position(|item| *item == id));

    let (queue, current) = if dto.shuffle {
        ids.shuffle(&mut rand::rng());
        if let Some(id) = dto.file_id
            && let Some(index) = ids.iter().position(|item| *item == id)
        {
            ids.swap(0, index);
        }
        ids.truncate(PLAYER_QUEUE_MAX);
        (ids, 0)
    } else {
        let start = picked.unwrap_or(0);
        let from = start.min(ids.len().saturating_sub(PLAYER_QUEUE_MAX));
        let end = (from + PLAYER_QUEUE_MAX).min(ids.len());
        (ids[from..end].to_vec(), start - from)
    };
    let position = if picked.is_some() && dto.position.is_finite() {
        dto.position.max(0.0)
    } else {
        0.0
    };

    update_player_state_use_case::execute(
        context,
        user,
        PlayerStateUpdateDTO {
            queue,
            current,
            position,
            shuffle: dto.shuffle,
            repeat: dto.repeat,
        },
    )
    .await?;
    get_player_state_use_case::execute(context, user).await
}

async fn library_ids(
    context: &Context,
    user: &User,
    dto: &PlayerPlayDTO,
) -> Result<Vec<i32>, ErrorDTO> {
    let name = dto
        .name
        .as_deref()
        .map(str::trim)
        .filter(|name| !name.is_empty());
    let (uploads, _) = upload_repository::search_by_user(
        context,
        user.id,
        UploadKind::File.as_ref(),
        None,
        name,
        None,
        Some(dto.media.content_type_prefixes()),
        &[(UploadOrderByField::Name, SortOrder::Asc)],
        None,
        None,
    )
    .await
    .map_err(ErrorDTO::map_internal_error)?;
    Ok(uploads.into_iter().map(|upload| upload.id).collect())
}
