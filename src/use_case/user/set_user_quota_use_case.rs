use axum::http::StatusCode;
use uuid::Uuid;

use crate::{
    core::{
        context::Context,
        dto::{error_dto::ErrorDTO, response_dto::ResponseDTO},
    },
    dto::user_dto::{UserDTO, UserQuotaDTO},
    repository::user_repository,
    service::user_service,
};

pub async fn execute(
    context: &Context,
    user_id: Uuid,
    dto: UserQuotaDTO,
) -> Result<ResponseDTO<UserDTO>, ErrorDTO> {
    let mut user = user_service::read(context, user_id).await?;
    user.storage_quota_bytes = dto
        .quota_bytes
        .map(|bytes| i64::try_from(bytes).unwrap_or(i64::MAX));
    let user = user_repository::update(context, user)
        .await
        .map_err(ErrorDTO::map_internal_error)?;
    Ok(ResponseDTO::new(
        StatusCode::OK,
        user_service::admin_dto(context, &user).await?,
    ))
}
