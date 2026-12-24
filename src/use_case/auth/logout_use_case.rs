use axum::http::{HeaderMap, StatusCode};

use crate::{
    core::{
        context::Context,
        dto::{error_dto::ErrorDTO, response_dto::ResponseDTO},
    },
    repository::auth::refresh_token_repository,
    service::auth::{cookie_service, session_service},
};

pub async fn execute(context: &Context, headers: HeaderMap) -> Result<ResponseDTO<()>, ErrorDTO> {
    // Ends this device's sign-in, or just its token when it predates sessions.
    if let Some(refresh_token) = cookie_service::get_token_from_cookies(&headers, "refresh_token") {
        let record = refresh_token_repository::find_by_token(context, &refresh_token)
            .await
            .map_err(ErrorDTO::map_internal_error)?;
        match record.and_then(|record| record.session_id) {
            Some(session_id) => session_service::end_sessions(context, &[session_id]).await?,
            None => refresh_token_repository::delete_by_token(context, &refresh_token)
                .await
                .map_err(ErrorDTO::map_internal_error)?,
        }
    }

    // Create response headers to clear cookies
    let mut response_headers = HeaderMap::new();
    cookie_service::clear_auth_cookies(&mut response_headers);

    Ok(ResponseDTO::with_headers(
        StatusCode::NO_CONTENT,
        (),
        response_headers,
    ))
}
