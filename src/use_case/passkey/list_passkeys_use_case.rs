use axum::http::StatusCode;

use crate::{
    core::{
        context::Context,
        dto::{error_dto::ErrorDTO, response_dto::ResponseDTO},
    },
    dto::passkey_dto::PasskeyDTO,
    repository::auth::passkey_repository,
    service::auth::session_service,
};

pub async fn execute(context: &Context) -> Result<ResponseDTO<Vec<PasskeyDTO>>, ErrorDTO> {
    let user = session_service::require_user(context)?;
    let passkeys = passkey_repository::find_by_user(context, user.id)
        .await
        .map_err(ErrorDTO::map_internal_error)?;
    Ok(ResponseDTO::new(
        StatusCode::OK,
        passkeys.into_iter().map(PasskeyDTO::from).collect(),
    ))
}
