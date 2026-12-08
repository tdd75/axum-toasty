use axum::http::StatusCode;

use crate::{
    core::{
        context::Context,
        dto::{error_dto::ErrorDTO, response_dto::ResponseDTO},
    },
    dto::system_config_dto::SystemConfigDTO,
    repository::system_config_repository,
    service::system_config_service,
};

pub async fn execute(
    context: &Context,
    key: &str,
) -> Result<ResponseDTO<SystemConfigDTO>, ErrorDTO> {
    let def = system_config_service::read_def(context, key)?;
    let config = system_config_repository::find_by_key(context, def.key)
        .await
        .map_err(ErrorDTO::map_internal_error)?;
    Ok(ResponseDTO::new(
        StatusCode::OK,
        system_config_service::dto(context, def, config.as_ref()),
    ))
}
