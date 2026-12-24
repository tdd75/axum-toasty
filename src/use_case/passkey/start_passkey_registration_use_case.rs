use axum::http::StatusCode;
use webauthn_rs::prelude::CredentialID;
use webauthn_rs_core::proto::ResidentKeyRequirement;

use crate::{
    core::{
        context::Context,
        dto::{error_dto::ErrorDTO, response_dto::ResponseDTO},
    },
    dto::passkey_dto::PasskeyRegistrationOptionsDTO,
    repository::auth::passkey_repository,
    service::{auth::passkey_service, auth::session_service},
};

pub async fn execute(
    context: &Context,
) -> Result<ResponseDTO<PasskeyRegistrationOptionsDTO>, ErrorDTO> {
    let user = session_service::require_user(context)?;
    let passkeys = passkey_repository::find_by_user(context, user.id)
        .await
        .map_err(ErrorDTO::map_internal_error)?;
    let handle = passkeys
        .first()
        .map_or(user.id, |passkey| passkey.user_handle);
    let existing: Vec<CredentialID> = passkeys
        .into_iter()
        .filter_map(|p| serde_json::from_str::<webauthn_rs::prelude::Passkey>(&p.credential).ok())
        .map(|p| p.cred_id().clone())
        .collect();

    let display_name = user.resolved_display_name();
    let (mut options, state) = passkey_service::relying_party()?
        .start_passkey_registration(
            handle,
            &user.email,
            if display_name.is_empty() {
                &user.email
            } else {
                &display_name
            },
            Some(existing),
        )
        .map_err(ErrorDTO::map_internal_error)?;
    // Sign-in has no email step, so the key must be discoverable.
    if let Some(selection) = options.public_key.authenticator_selection.as_mut() {
        selection.resident_key = Some(ResidentKeyRequirement::Required);
        selection.require_resident_key = true;
    }

    let token = passkey_service::save_challenge(context, Some(user.id), &state).await?;
    Ok(ResponseDTO::new(
        StatusCode::OK,
        PasskeyRegistrationOptionsDTO { token, options },
    ))
}
