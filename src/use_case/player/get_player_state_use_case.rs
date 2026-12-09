use std::collections::HashMap;

use axum::http::StatusCode;

use crate::{
    constant::UploadKind,
    core::{
        context::Context,
        dto::{error_dto::ErrorDTO, response_dto::ResponseDTO},
    },
    dto::player_dto::{PlayerStateDTO, RepeatMode},
    model::user::User,
    repository::{player_state_repository, upload_repository},
    service::upload_service,
};

pub async fn execute(
    context: &Context,
    user: &User,
) -> Result<ResponseDTO<PlayerStateDTO>, ErrorDTO> {
    let Some(state) = player_state_repository::find_by_user(context, user.id)
        .await
        .map_err(ErrorDTO::map_internal_error)?
    else {
        return Ok(ResponseDTO::new(StatusCode::OK, empty_state()));
    };

    let ids: Vec<i32> = serde_json::from_str(&state.queue).unwrap_or_default();
    let mut found: HashMap<i32, _> =
        upload_repository::find_attached_by_ids(context, user.id, UploadKind::File.as_ref(), &ids)
            .await
            .map_err(ErrorDTO::map_internal_error)?
            .into_iter()
            .map(|upload| (upload.id, upload))
            .collect();
    let current_id = usize::try_from(state.current)
        .ok()
        .and_then(|index| ids.get(index).copied());
    let kept: Vec<i32> = ids
        .into_iter()
        .filter(|id| found.contains_key(id))
        .collect();

    // A deleted current track restarts from the top of whatever is left.
    let (current, position) =
        match current_id.and_then(|id| kept.iter().position(|kept| *kept == id)) {
            Some(index) => (index, state.position_ms as f64 / 1000.0),
            None => (0, 0.0),
        };

    let mut queue = Vec::with_capacity(kept.len());
    for id in kept {
        if let Some(upload) = found.remove(&id) {
            queue.push(upload_service::file_dto(context, upload).await?);
        }
    }

    Ok(ResponseDTO::new(
        StatusCode::OK,
        PlayerStateDTO {
            queue,
            current,
            position,
            shuffle: state.shuffle,
            repeat: RepeatMode::parse(&state.repeat),
            updated_at: Some(state.updated_at),
        },
    ))
}

fn empty_state() -> PlayerStateDTO {
    PlayerStateDTO {
        queue: Vec::new(),
        current: 0,
        position: 0.0,
        shuffle: false,
        repeat: RepeatMode::Off,
        updated_at: None,
    }
}
