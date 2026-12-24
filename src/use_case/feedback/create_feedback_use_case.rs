use axum::http::StatusCode;
use rust_i18n::t;

use crate::{
    constant::{
        FEEDBACK_MESSAGE_MAX, FEEDBACK_PAGE_URL_MAX, FEEDBACK_TITLE_MAX, FEEDBACK_USER_AGENT_MAX,
    },
    core::{
        context::Context,
        dto::{error_dto::ErrorDTO, response_dto::ResponseDTO},
    },
    dto::feedback_dto::{CreateFeedbackDTO, FeedbackDTO, FeedbackStatus},
    repository::feedback_repository::{self, NewFeedback},
};

pub async fn execute(
    context: &Context,
    dto: CreateFeedbackDTO,
    user_agent: String,
) -> Result<ResponseDTO<FeedbackDTO>, ErrorDTO> {
    let current_user = context.user.as_ref().ok_or_else(|| {
        ErrorDTO::new(
            StatusCode::UNAUTHORIZED,
            t!("auth.user_not_authenticated", locale = &context.locale).to_string(),
        )
    })?;

    let title = dto.title.trim().to_string();
    let message = dto.message.trim().to_string();
    let page_url = dto.page_url.trim().to_string();

    if title.is_empty()
        || title.chars().count() > FEEDBACK_TITLE_MAX
        || message.is_empty()
        || message.chars().count() > FEEDBACK_MESSAGE_MAX
        || page_url.chars().count() > FEEDBACK_PAGE_URL_MAX
    {
        return Err(ErrorDTO::new(
            StatusCode::BAD_REQUEST,
            t!("feedback.invalid", locale = &context.locale).to_string(),
        ));
    }

    let created = feedback_repository::create(
        context,
        current_user.id,
        NewFeedback {
            kind: dto.kind.as_ref().to_string(),
            status: FeedbackStatus::Open.as_ref().to_string(),
            title,
            message,
            page_url,
            user_agent: user_agent.chars().take(FEEDBACK_USER_AGENT_MAX).collect(),
        },
    )
    .await
    .map_err(ErrorDTO::map_internal_error)?;

    Ok(ResponseDTO::new(
        StatusCode::CREATED,
        FeedbackDTO::from_model(created, Some(current_user)),
    ))
}
