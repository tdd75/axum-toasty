use axum::http::StatusCode;

use crate::{
    core::{
        context::Context,
        dto::{error_dto::ErrorDTO, response_dto::ResponseDTO},
    },
    dto::passkey_dto::PasskeyLoginOptionsDTO,
    service::auth::passkey_service,
};

pub async fn execute(context: &Context) -> Result<ResponseDTO<PasskeyLoginOptionsDTO>, ErrorDTO> {
    let (mut options, state) = passkey_service::relying_party()?
        .start_discoverable_authentication()
        .map_err(ErrorDTO::map_internal_error)?;
    // The client decides between the autofill prompt and a button.
    options.mediation = None;
    let token = passkey_service::save_challenge(context, None, &state).await?;
    Ok(ResponseDTO::new(
        StatusCode::OK,
        PasskeyLoginOptionsDTO { token, options },
    ))
}
