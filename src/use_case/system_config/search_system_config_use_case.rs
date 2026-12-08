use axum::http::StatusCode;

use crate::{
    constant::SYSTEM_CONFIGS,
    core::{
        context::Context,
        dto::{error_dto::ErrorDTO, response_dto::ResponseDTO},
    },
    dto::system_config_dto::SystemConfigListDTO,
    repository::system_config_repository,
    service::system_config_service,
};

/// Every declared config with the value in effect.
pub async fn execute(context: &Context) -> Result<ResponseDTO<SystemConfigListDTO>, ErrorDTO> {
    let stored = system_config_repository::find_all(context)
        .await
        .map_err(ErrorDTO::map_internal_error)?;
    let items = SYSTEM_CONFIGS
        .iter()
        .map(|def| {
            let config = stored.iter().find(|config| config.key == def.key);
            system_config_service::dto(context, def, config)
        })
        .collect();
    Ok(ResponseDTO::new(
        StatusCode::OK,
        SystemConfigListDTO { items },
    ))
}
