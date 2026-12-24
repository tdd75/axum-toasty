use axum::http::StatusCode;
use rust_i18n::t;
use webauthn_rs::prelude::PasskeyRegistration;

use crate::{
    core::{
        context::Context,
        dto::{error_dto::ErrorDTO, response_dto::ResponseDTO},
    },
    dto::passkey_dto::{FinishPasskeyRegistrationDTO, PasskeyDTO},
    model::auth::passkey::Passkey,
    repository::auth::passkey_repository,
    service::{auth::passkey_service, auth::session_service},
    util::auth::webauthn::encode_credential_id,
};

const NAME_MAX_CHARS: usize = 64;

pub async fn execute(
    context: &Context,
    dto: FinishPasskeyRegistrationDTO,
) -> Result<ResponseDTO<PasskeyDTO>, ErrorDTO> {
    let user = session_service::require_user(context)?;
    let (owner, state): (_, PasskeyRegistration) =
        passkey_service::take_challenge(context, &dto.token).await?;
    if owner != Some(user.id) {
        return Err(passkey_service::invalid(context));
    }
    let key = passkey_service::relying_party()?
        .finish_passkey_registration(&dto.credential, &state)
        .map_err(|_| passkey_service::invalid(context))?;

    let credential_id = encode_credential_id(key.cred_id());
    if passkey_repository::find_by_credential_id(context, &credential_id)
        .await
        .map_err(ErrorDTO::map_internal_error)?
        .is_some()
    {
        return Err(ErrorDTO::new(
            StatusCode::CONFLICT,
            t!("passkey.already_registered", locale = &context.locale).to_string(),
        ));
    }

    let name = dto
        .name
        .as_deref()
        .map(str::trim)
        .filter(|n| !n.is_empty())
        .map(|n| n.chars().take(NAME_MAX_CHARS).collect())
        .unwrap_or_else(|| t!("passkey.default_name", locale = &context.locale).to_string());
    let passkey = passkey_repository::create(
        context,
        Passkey {
            user_id: user.id,
            user_handle: passkey_service::user_handle(context, user.id).await?,
            credential_id,
            name,
            credential: serde_json::to_string(&key).map_err(ErrorDTO::map_internal_error)?,
            ..Default::default()
        },
    )
    .await
    .map_err(ErrorDTO::map_internal_error)?;
    Ok(ResponseDTO::new(StatusCode::CREATED, passkey.into()))
}
