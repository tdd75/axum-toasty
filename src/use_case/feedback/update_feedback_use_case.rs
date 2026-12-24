use axum::http::StatusCode;
use rust_i18n::t;
use uuid::Uuid;

use crate::{
    constant::FEEDBACK_ADMIN_NOTE_MAX,
    core::{
        context::Context,
        dto::{error_dto::ErrorDTO, response_dto::ResponseDTO},
    },
    dto::feedback_dto::{FeedbackDTO, UpdateFeedbackDTO},
    repository::{feedback_repository, user_repository},
};

pub async fn execute(
    context: &Context,
    id: Uuid,
    dto: UpdateFeedbackDTO,
) -> Result<ResponseDTO<FeedbackDTO>, ErrorDTO> {
    if let Some(note) = &dto.admin_note
        && note.chars().count() > FEEDBACK_ADMIN_NOTE_MAX
    {
        return Err(ErrorDTO::new(
            StatusCode::BAD_REQUEST,
            t!("feedback.invalid", locale = &context.locale).to_string(),
        ));
    }

    let mut feedback = feedback_repository::find_by_id(context, id)
        .await
        .map_err(ErrorDTO::map_internal_error)?
        .ok_or_else(|| {
            ErrorDTO::new(
                StatusCode::NOT_FOUND,
                t!("feedback.not_found", locale = &context.locale).to_string(),
            )
        })?;

    let status = dto
        .status
        .map(|s| s.as_ref().to_string())
        .unwrap_or_else(|| feedback.status.clone());
    let admin_note = dto
        .admin_note
        .map(|note| note.trim().to_string())
        .unwrap_or_else(|| feedback.admin_note.clone());

    feedback_repository::update(context, &mut feedback, status, admin_note)
        .await
        .map_err(ErrorDTO::map_internal_error)?;

    let author = user_repository::find_by_id(context, feedback.user_id)
        .await
        .map_err(ErrorDTO::map_internal_error)?;

    Ok(ResponseDTO::new(
        StatusCode::OK,
        FeedbackDTO::from_model(feedback, author.as_ref()),
    ))
}
