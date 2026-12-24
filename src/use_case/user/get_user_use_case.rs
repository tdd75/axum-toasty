use crate::{
    core::{
        context::Context,
        dto::{error_dto::ErrorDTO, response_dto::ResponseDTO},
    },
    dto::user_dto::UserDTO,
    repository::user_repository,
    service::user_service,
};
use axum::http::StatusCode;
use rust_i18n::t;
use uuid::Uuid;

pub async fn execute(context: &Context, user_id: Uuid) -> Result<ResponseDTO<UserDTO>, ErrorDTO> {
    let user = user_repository::find_by_id(context, user_id)
        .await
        .map_err(ErrorDTO::map_internal_error)?;

    match user {
        Some(u) => {
            let user_dto = user_service::admin_dto(context, &u).await?;

            Ok(ResponseDTO::new(StatusCode::OK, user_dto))
        }
        None => Err(ErrorDTO::new(
            StatusCode::NOT_FOUND,
            t!(
                "user.not_found_with_id",
                id = user_id,
                locale = &context.locale
            )
            .to_string(),
        )),
    }
}
