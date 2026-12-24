use axum::http::StatusCode;
use uuid::Uuid;

use crate::{
    core::{
        context::Context,
        dto::{error_dto::ErrorDTO, response_dto::ResponseDTO},
    },
    dto::user_dto::{UserDTO, UserRoleDTO},
    repository::user_repository,
    service::user_service,
};

pub async fn execute(
    context: &Context,
    user_id: Uuid,
    dto: UserRoleDTO,
) -> Result<ResponseDTO<UserDTO>, ErrorDTO> {
    user_service::validate_role(&dto.role, &context.locale)?;
    let mut user = user_service::read(context, user_id).await?;
    if user.role != dto.role {
        // An admin demoting themselves could leave nobody able to manage users.
        user_service::ensure_not_self(context, user_id, "user.cannot_change_own_role")?;
        user.role = dto.role;
        user = user_repository::update(context, user)
            .await
            .map_err(ErrorDTO::map_internal_error)?;
    }
    Ok(ResponseDTO::new(
        StatusCode::OK,
        user_service::admin_dto(context, &user).await?,
    ))
}
