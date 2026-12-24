use axum::http::StatusCode;
use rust_i18n::t;
use uuid::Uuid;

use crate::{
    constant::ROLE_ADMIN,
    core::{
        context::Context,
        dto::{error_dto::ErrorDTO, response_dto::ResponseDTO},
    },
    repository::feedback_repository,
};

pub async fn execute(context: &Context, id: Uuid) -> Result<ResponseDTO<()>, ErrorDTO> {
    let current_user = context.user.as_ref().ok_or_else(|| {
        ErrorDTO::new(
            StatusCode::UNAUTHORIZED,
            t!("auth.user_not_authenticated", locale = &context.locale).to_string(),
        )
    })?;

    let feedback = feedback_repository::find_by_id(context, id)
        .await
        .map_err(ErrorDTO::map_internal_error)?
        .ok_or_else(|| {
            ErrorDTO::new(
                StatusCode::NOT_FOUND,
                t!("feedback.not_found", locale = &context.locale).to_string(),
            )
        })?;

    if current_user.role != ROLE_ADMIN && feedback.user_id != current_user.id {
        return Err(ErrorDTO::new(
            StatusCode::NOT_FOUND,
            t!("feedback.not_found", locale = &context.locale).to_string(),
        ));
    }

    feedback_repository::delete(context, feedback)
        .await
        .map_err(ErrorDTO::map_internal_error)?;

    Ok(ResponseDTO::new(StatusCode::NO_CONTENT, ()))
}
