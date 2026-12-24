use axum::http::StatusCode;
use rust_i18n::t;
use uuid::Uuid;

use crate::{
    core::{
        context::Context,
        dto::{error_dto::ErrorDTO, response_dto::ResponseDTO},
    },
    service::user_service,
};

pub async fn execute(context: &Context, user_id: Uuid) -> Result<ResponseDTO<()>, ErrorDTO> {
    if context.user.as_ref().map(|user| user.id) == Some(user_id) {
        return Err(ErrorDTO::new(
            StatusCode::BAD_REQUEST,
            t!("user.cannot_delete_self", locale = &context.locale).to_string(),
        ));
    }
    user_service::delete_user(context, user_id).await?;
    Ok(ResponseDTO::new(StatusCode::NO_CONTENT, ()))
}
