use axum::http::StatusCode;
use uuid::Uuid;

use crate::{
    core::{
        context::Context,
        dto::{error_dto::ErrorDTO, response_dto::ResponseDTO},
    },
    service::{auth::session_service, user_service},
};

/// Signs the user out on every device.
pub async fn execute(context: &Context, user_id: Uuid) -> Result<ResponseDTO<()>, ErrorDTO> {
    let user = user_service::read(context, user_id).await?;
    session_service::revoke_sessions(context, user.id).await?;
    Ok(ResponseDTO::new(StatusCode::NO_CONTENT, ()))
}
