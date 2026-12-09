#[allow(unused_imports)]
use axum::http::StatusCode;
use axum::{Extension, Json};

use crate::{
    core::{
        context::Context,
        dto::{error_dto::ErrorDTO, response_dto::ResponseDTO},
    },
    dto::player_dto::{PlayerStateDTO, PlayerStateUpdateDTO},
    model::user::User,
    use_case::player::{get_player_state_use_case, update_player_state_use_case},
};

#[utoipa::path(
    get,
    path = "/api/v1/player/",
    tags = ["Player"],
    security(("bearer_auth" = [])),
    responses((status = StatusCode::OK, body = PlayerStateDTO)),
)]
pub async fn get_player_state(
    Extension(current_user): Extension<User>,
    Extension(context): Extension<Context>,
) -> Result<ResponseDTO<PlayerStateDTO>, ErrorDTO> {
    get_player_state_use_case::execute(&context, &current_user).await
}

#[utoipa::path(
    put,
    path = "/api/v1/player/",
    tags = ["Player"],
    security(("bearer_auth" = [])),
    request_body(content = PlayerStateUpdateDTO),
    responses((status = StatusCode::NO_CONTENT)),
)]
pub async fn update_player_state(
    Extension(current_user): Extension<User>,
    Extension(context): Extension<Context>,
    Json(dto): Json<PlayerStateUpdateDTO>,
) -> Result<ResponseDTO<()>, ErrorDTO> {
    update_player_state_use_case::execute(&context, &current_user, dto).await
}
