use axum::http::StatusCode;

use crate::{
    core::{
        context::Context,
        dto::{error_dto::ErrorDTO, response_dto::ResponseDTO},
    },
    repository::system_config_repository,
    service::system_config_service,
};

/// Drops the override so the default applies again.
pub async fn execute(context: &Context, key: &str) -> Result<ResponseDTO<()>, ErrorDTO> {
    let def = system_config_service::read_def(context, key)?;
    let config = system_config_repository::find_by_key(context, def.key)
        .await
        .map_err(ErrorDTO::map_internal_error)?;
    if let Some(config) = config {
        system_config_repository::delete(context, config)
            .await
            .map_err(ErrorDTO::map_internal_error)?;
    }
    Ok(ResponseDTO::new(StatusCode::NO_CONTENT, ()))
}
