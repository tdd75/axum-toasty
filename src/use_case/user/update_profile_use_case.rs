use axum::http::StatusCode;
use rust_i18n::t;

use crate::{
    constant::UploadKind,
    core::{
        context::Context,
        dto::{error_dto::ErrorDTO, response_dto::ResponseDTO},
    },
    dto::auth_dto::{ProfileDTO, UpdateProfileDTO},
    repository::user_repository,
    service::{upload_service, user_service},
};

pub async fn execute(
    context: &Context,
    dto: UpdateProfileDTO,
    fields: Vec<String>,
) -> Result<ResponseDTO<ProfileDTO>, ErrorDTO> {
    // Get current user from context
    let current_user = context.user.as_ref().ok_or_else(|| {
        ErrorDTO::new(
            StatusCode::UNAUTHORIZED,
            t!("auth.user_not_authenticated", locale = &context.locale).to_string(),
        )
    })?;

    let mut user = current_user.clone();
    let mut old_avatar = None;

    // Only update fields that were provided
    for field in fields {
        match field.as_str() {
            "first_name" => user.first_name = dto.first_name.clone(),
            "last_name" => user.last_name = dto.last_name.clone(),
            "display_name" => user.display_name = dto.display_name.clone(),
            "phone" => {
                user.phone = user_service::normalize_phone(dto.phone.as_deref(), &context.locale)?
            }
            "avatar_upload_id" => {
                let avatar = match dto.avatar_upload_id {
                    Some(id) => {
                        let upload =
                            upload_service::attach(context, id, UploadKind::Avatar).await?;
                        Some(upload_service::storage(context)?.url_of(&upload.object_key))
                    }
                    None => None,
                };
                old_avatar = std::mem::replace(&mut user.avatar, avatar);
            }
            _ => {}
        }
    }

    user.display_name = Some(user.resolved_display_name());

    // Update the user
    let updated_user = user_repository::update(context, user)
        .await
        .map_err(ErrorDTO::map_internal_error)?;

    if let Some(url) = old_avatar {
        upload_service::release(context, &url).await;
    }

    // Convert to ProfileDTO
    let profile_dto = ProfileDTO::from(updated_user);

    Ok(ResponseDTO::new(StatusCode::OK, profile_dto))
}
