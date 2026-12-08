use axum::http::StatusCode;
use rust_i18n::t;

use crate::{
    core::{
        context::Context,
        dto::{error_dto::ErrorDTO, response_dto::ResponseDTO},
    },
    dto::system_config_dto::{SystemConfigCreateDTO, SystemConfigDTO},
    repository::system_config_repository,
    service::system_config_service,
};

/// Overrides a default; use update for a key that is already set.
pub async fn execute(
    context: &Context,
    dto: SystemConfigCreateDTO,
) -> Result<ResponseDTO<SystemConfigDTO>, ErrorDTO> {
    let def = system_config_service::read_def(context, &dto.key)?;
    system_config_service::validate(context, def, dto.value)?;
    let existing = system_config_repository::find_by_key(context, def.key)
        .await
        .map_err(ErrorDTO::map_internal_error)?;
    if existing.is_some() {
        return Err(ErrorDTO::new(
            StatusCode::CONFLICT,
            t!("config.exists", locale = &context.locale).to_string(),
        ));
    }
    let config = system_config_repository::create(context, def.key, dto.value.to_string())
        .await
        .map_err(ErrorDTO::map_internal_error)?;
    Ok(ResponseDTO::new(
        StatusCode::CREATED,
        system_config_service::dto(context, def, Some(&config)),
    ))
}
