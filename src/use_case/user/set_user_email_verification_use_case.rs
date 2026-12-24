use axum::http::StatusCode;
use uuid::Uuid;

use crate::{
    core::{
        context::Context,
        dto::{error_dto::ErrorDTO, response_dto::ResponseDTO},
    },
    dto::user_dto::{UserDTO, UserEmailVerificationDTO},
    repository::user_repository,
    service::user_service,
};

pub async fn execute(
    context: &Context,
    user_id: Uuid,
    dto: UserEmailVerificationDTO,
) -> Result<ResponseDTO<UserDTO>, ErrorDTO> {
    let mut user = user_service::read(context, user_id).await?;
    if !dto.verified {
        user.email_verified_at = None;
    } else if user.email_verified_at.is_none() {
        user.email_verified_at = Some(chrono::Utc::now().to_rfc3339());
    }
    let user = user_repository::update(context, user)
        .await
        .map_err(ErrorDTO::map_internal_error)?;
    Ok(ResponseDTO::new(
        StatusCode::OK,
        user_service::admin_dto(context, &user).await?,
    ))
}
