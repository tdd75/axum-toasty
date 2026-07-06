use axum::http::StatusCode;
use webauthn_rs::prelude::CredentialID;
use webauthn_rs_core::proto::ResidentKeyRequirement;

use crate::{
    core::{
        context::Context,
        dto::{error_dto::ErrorDTO, response_dto::ResponseDTO},
    },
    dto::passkey_dto::PasskeyRegistrationOptionsDTO,
    repository::passkey_repository,
    service::{auth_service, passkey_service},
};

pub async fn execute(
    context: &Context,
) -> Result<ResponseDTO<PasskeyRegistrationOptionsDTO>, ErrorDTO> {
    let user = auth_service::require_user(context)?;
    let existing: Vec<CredentialID> = passkey_repository::find_by_user(context, user.id)
        .await
        .map_err(ErrorDTO::map_internal_error)?
        .into_iter()
        .filter_map(|p| serde_json::from_str::<webauthn_rs::prelude::Passkey>(&p.credential).ok())
        .map(|p| p.cred_id().clone())
        .collect();

    let display_name = [user.first_name.as_deref(), user.last_name.as_deref()]
        .into_iter()
        .flatten()
        .collect::<Vec<_>>()
        .join(" ");
    let (mut options, state) = passkey_service::relying_party()?
        .start_passkey_registration(
            user_handle(user.id),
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

/// Stable WebAuthn user handle for an account.
pub fn user_handle(user_id: i32) -> uuid::Uuid {
    uuid::Uuid::from_u128(user_id as u128)
}
