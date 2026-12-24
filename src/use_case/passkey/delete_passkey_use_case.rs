use axum::http::StatusCode;
use rust_i18n::t;
use uuid::Uuid;

use crate::{
    core::{
        context::Context,
        dto::{error_dto::ErrorDTO, response_dto::ResponseDTO},
    },
    repository::auth::passkey_repository,
    service::auth::session_service,
};

pub async fn execute(context: &Context, passkey_id: Uuid) -> Result<ResponseDTO<()>, ErrorDTO> {
    let user = session_service::require_user(context)?;
    let passkey = passkey_repository::find_by_id(context, passkey_id)
        .await
        .map_err(ErrorDTO::map_internal_error)?
        .filter(|p| p.user_id == user.id)
        .ok_or_else(|| {
            ErrorDTO::new(
                StatusCode::NOT_FOUND,
                t!("passkey.not_found", locale = &context.locale).to_string(),
            )
        })?;
    passkey_repository::delete(context, passkey)
        .await
        .map_err(ErrorDTO::map_internal_error)?;
    Ok(ResponseDTO::new(StatusCode::NO_CONTENT, ()))
}
