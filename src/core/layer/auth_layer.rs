use crate::config::app::AppState;
use crate::core::context::Context;
use crate::core::db::uow::new_transaction;
use crate::core::dto::error_dto::ErrorDTO;
use crate::core::layer::lang_layer::RequestLocale;
use crate::model::user::User;
use crate::service::auth::{
    cookie_service::{self, TokenType},
    session_service,
};
use axum::extract::State;
use axum::http::StatusCode;
use axum::{extract::Request, middleware::Next, response::Response};
use rust_i18n::t;
use uuid::Uuid;

/// The sign-in of the request's access token, for handlers and the transaction layer.
#[derive(Clone, Copy, Debug)]
pub struct CurrentSession(pub Option<Uuid>);

pub async fn auth_middleware(
    State(app_state): State<AppState>,
    mut req: Request,
    next: Next,
) -> Result<Response, ErrorDTO> {
    let headers = req.headers().clone();
    let uri_query = req.uri().query().map(|q| q.to_string());
    let locale = req
        .extensions()
        .get::<RequestLocale>()
        .map(|l| l.as_str().to_string());

    let (current_user, session_id) = new_transaction(&app_state, None, locale, move |context| {
        Box::pin(async move {
            let access_token = cookie_service::extract_token_from_header_or_cookie(
                &headers,
                TokenType::Access,
                &context.locale,
            )
            .await
            .or_else(|_| {
                // Try to get token from query parameters (for WebSocket connections)
                uri_query
                    .as_ref()
                    .and_then(|query| cookie_service::get_token_from_query_params(query, "token"))
                    .ok_or_else(|| {
                        ErrorDTO::new(
                            axum::http::StatusCode::UNAUTHORIZED,
                            t!("auth.access_token_not_found", locale = &context.locale).to_string(),
                        )
                    })
            })?;

            session_service::authenticate(context, &access_token).await
        })
    })
    .await?;

    req.extensions_mut().insert(current_user);
    req.extensions_mut().insert(CurrentSession(session_id));

    Ok(next.run(req).await)
}

pub fn authorize_role(
    context: &Context,
    current_user: &User,
    required_role: &str,
) -> Result<(), ErrorDTO> {
    if !current_user.role.eq_ignore_ascii_case(required_role) {
        let message = t!(
            "authorization.role_required",
            role = localized_role(required_role, &context.locale),
            locale = &context.locale
        )
        .to_string();
        return Err(ErrorDTO::new(StatusCode::FORBIDDEN, message));
    }

    Ok(())
}

fn localized_role(role: &str, locale: &str) -> String {
    let key = match role {
        "admin" => "authorization.role.admin",
        "user" => "authorization.role.user",
        _ => "authorization.role.unknown",
    };

    t!(key, locale = locale).to_string()
}
