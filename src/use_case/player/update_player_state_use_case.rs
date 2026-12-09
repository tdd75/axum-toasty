use axum::http::StatusCode;
use rust_i18n::t;

use crate::{
    constant::PLAYER_QUEUE_MAX,
    core::{
        context::Context,
        dto::{error_dto::ErrorDTO, response_dto::ResponseDTO},
    },
    dto::player_dto::PlayerStateUpdateDTO,
    model::{player_state::PlayerState, user::User},
    repository::player_state_repository,
};

/// Saves the player for this user; the latest save wins across devices.
pub async fn execute(
    context: &Context,
    user: &User,
    dto: PlayerStateUpdateDTO,
) -> Result<ResponseDTO<()>, ErrorDTO> {
    validate(context, &dto)?;
    let state = PlayerState {
        user_id: user.id,
        queue: serde_json::to_string(&dto.queue).map_err(ErrorDTO::map_internal_error)?,
        current: dto.current as i32,
        position_ms: (dto.position * 1000.0).round() as i64,
        shuffle: dto.shuffle,
        repeat: dto.repeat.as_str().to_string(),
        updated_at: chrono::Utc::now().to_rfc3339(),
        ..Default::default()
    };

    let stored = player_state_repository::find_by_user(context, user.id)
        .await
        .map_err(ErrorDTO::map_internal_error)?;
    match stored {
        Some(stored) => player_state_repository::update(context, stored, state).await,
        None => player_state_repository::create(context, state)
            .await
            .map(|_| ()),
    }
    .map_err(ErrorDTO::map_internal_error)?;
    Ok(ResponseDTO::new(StatusCode::NO_CONTENT, ()))
}

fn validate(context: &Context, dto: &PlayerStateUpdateDTO) -> Result<(), ErrorDTO> {
    let bad_request = |key: &str| {
        ErrorDTO::new(
            StatusCode::BAD_REQUEST,
            t!(key, locale = &context.locale, max = PLAYER_QUEUE_MAX).to_string(),
        )
    };
    if dto.queue.len() > PLAYER_QUEUE_MAX {
        return Err(bad_request("player.queue_too_long"));
    }
    let current_ok = dto.current < dto.queue.len() || (dto.queue.is_empty() && dto.current == 0);
    if !current_ok || !dto.position.is_finite() || dto.position < 0.0 {
        return Err(bad_request("player.invalid_state"));
    }
    Ok(())
}
