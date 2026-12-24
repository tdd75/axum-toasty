use axum::http::{HeaderMap, StatusCode};
use webauthn_rs::prelude::{DiscoverableAuthentication, Passkey};

use crate::{
    core::{
        context::Context,
        dto::{error_dto::ErrorDTO, response_dto::ResponseDTO},
    },
    dto::passkey_dto::FinishPasskeyLoginDTO,
    repository::{auth::passkey_repository, user_repository},
    service::{auth::passkey_service, auth::session_service},
    util::auth::webauthn::encode_credential_id,
};

pub async fn execute(
    context: &Context,
    dto: FinishPasskeyLoginDTO,
    headers: &HeaderMap,
) -> Result<ResponseDTO<()>, ErrorDTO> {
    let (_, state): (_, DiscoverableAuthentication) =
        passkey_service::take_challenge(context, &dto.token).await?;
    let relying_party = passkey_service::relying_party()?;
    let (handle, credential_id) = relying_party
        .identify_discoverable_authentication(&dto.credential)
        .map_err(|_| passkey_service::invalid(context))?;

    let stored =
        passkey_repository::find_by_credential_id(context, &encode_credential_id(credential_id))
            .await
            .map_err(ErrorDTO::map_internal_error)?
            .filter(|p| p.user_handle == handle)
            .ok_or_else(|| passkey_service::invalid(context))?;
    let mut key: Passkey =
        serde_json::from_str(&stored.credential).map_err(ErrorDTO::map_internal_error)?;
    let result = relying_party
        .finish_discoverable_authentication_v2(&dto.credential, state, &key)
        .map_err(|_| passkey_service::invalid(context))?;

    let user = user_repository::find_by_id(context, stored.user_id)
        .await
        .map_err(ErrorDTO::map_internal_error)?
        .filter(|u| u.email_verified_at.is_some())
        .ok_or_else(|| passkey_service::invalid(context))?;

    session_service::ensure_active(&user, StatusCode::FORBIDDEN, &context.locale)?;
    key.update_credential(&result);
    let credential = serde_json::to_string(&key).map_err(ErrorDTO::map_internal_error)?;
    passkey_repository::record_use(context, stored, credential)
        .await
        .map_err(ErrorDTO::map_internal_error)?;

    let cookies = session_service::start_session(context, user.id, headers).await?;
    Ok(ResponseDTO::with_headers(
        StatusCode::NO_CONTENT,
        (),
        cookies,
    ))
}
