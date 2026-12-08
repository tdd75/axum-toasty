use axum::http::StatusCode;

use crate::{
    core::{
        context::Context,
        dto::{error_dto::ErrorDTO, response_dto::ResponseDTO},
    },
    dto::system_config_dto::{SystemConfigDTO, SystemConfigUpdateDTO},
    repository::system_config_repository,
    service::system_config_service,
};

/// Sets the value, creating the override when the key still uses its default.
pub async fn execute(
    context: &Context,
    key: &str,
    dto: SystemConfigUpdateDTO,
) -> Result<ResponseDTO<SystemConfigDTO>, ErrorDTO> {
    let def = system_config_service::read_def(context, key)?;
    system_config_service::validate(context, def, dto.value)?;
    let existing = system_config_repository::find_by_key(context, def.key)
        .await
        .map_err(ErrorDTO::map_internal_error)?;
    let value = dto.value.to_string();
    let config = match existing {
        Some(config) => system_config_repository::update_value(context, config, value).await,
        None => system_config_repository::create(context, def.key, value).await,
    }
    .map_err(ErrorDTO::map_internal_error)?;
    Ok(ResponseDTO::new(
        StatusCode::OK,
        system_config_service::dto(context, def, Some(&config)),
    ))
}
