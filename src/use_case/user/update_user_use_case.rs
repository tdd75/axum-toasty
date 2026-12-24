use axum::http::StatusCode;
use rust_i18n::t;
use uuid::Uuid;

use crate::{
    core::{
        context::Context,
        dto::{error_dto::ErrorDTO, response_dto::ResponseDTO},
    },
    dto::user_dto::{UserDTO, UserUpdateDTO},
    repository::user_repository,
    service::user_service,
};

pub async fn execute(
    context: &Context,
    id: Uuid,
    dto: UserUpdateDTO,
    fields: Vec<String>,
) -> Result<ResponseDTO<UserDTO>, ErrorDTO> {
    // First, find the existing user
    let existing_user = user_repository::find_by_id(context, id)
        .await
        .map_err(ErrorDTO::map_internal_error)?
        .ok_or_else(|| {
            ErrorDTO::new(
                StatusCode::NOT_FOUND,
                t!("user.not_found", locale = &context.locale).to_string(),
            )
        })?;

    let mut user_active = existing_user;

    // Only update fields that were provided
    for field in fields {
        match field.as_str() {
            "email" => {
                if let Some(email) = &dto.email {
                    let email = user_service::normalize_email(email);
                    // Validate email uniqueness before updating
                    user_service::validate_unique_email(context, &email, Some(id)).await?;
                    if email != user_active.email {
                        user_active.email_verified_at = None;
                    }
                    user_active.email = email;
                }
            }
            "first_name" => user_active.first_name = dto.first_name.clone(),
            "last_name" => user_active.last_name = dto.last_name.clone(),
            "phone" => {
                user_active.phone =
                    user_service::normalize_phone(dto.phone.as_deref(), &context.locale)?
            }
            _ => {}
        }
    }

    // Update the user
    let user_model = user_repository::update(context, user_active)
        .await
        .map_err(ErrorDTO::map_internal_error)?;

    let user_dto = user_service::admin_dto(context, &user_model).await?;

    Ok(ResponseDTO::new(StatusCode::OK, user_dto))
}
