use axum::extract::State;
use axum::{extract::Request, middleware::Next, response::Response};
use std::backtrace::Backtrace;

use crate::config::app::AppState;
use crate::core::context::Context;
use crate::core::dto::error_dto::ErrorDTO;
use crate::core::layer::auth_layer::CurrentSession;
use crate::core::layer::lang_layer::RequestLocale;
use crate::model::user::User;

/// Response extension that keeps writes made before a 4xx, such as a failed-attempt counter.
#[derive(Clone, Copy)]
pub struct CommitOnClientError;

pub async fn transaction_middleware(
    State(app_state): State<AppState>,
    mut req: Request,
    next: Next,
) -> Result<Response, ErrorDTO> {
    let txn = app_state.db.begin_transaction().await.map_err(|error| {
        let backtrace = Backtrace::capture();
        tracing::error!(error = %error, backtrace = %backtrace, "Failed to begin transaction");
        ErrorDTO::map_internal_error(error)
    })?;

    let current_user = req.extensions().get::<User>().cloned();
    let session_id = req
        .extensions()
        .get::<CurrentSession>()
        .and_then(|session| session.0);
    let locale = req
        .extensions()
        .get::<RequestLocale>()
        .map(|l| l.as_str().to_string());

    let mut context_builder = Context::builder(txn.clone());
    if let Some(locale) = locale {
        context_builder = context_builder.locale(locale);
    }
    if let Some(current_user) = current_user {
        context_builder = context_builder.user(current_user);
    }
    if let Some(session_id) = session_id {
        context_builder = context_builder.session_id(session_id);
    }
    if let Some(producer) = app_state.producer.clone() {
        context_builder = context_builder.producer(producer);
    }
    if let Some(storage) = app_state.storage.clone() {
        context_builder = context_builder.storage(storage);
    }
    let context = context_builder.build();

    req.extensions_mut().insert(context);

    let response = next.run(req).await;

    let status = response.status();
    let keep_on_client_error =
        status.is_client_error() && response.extensions().get::<CommitOnClientError>().is_some();
    if status.is_success() || status.is_redirection() || keep_on_client_error {
        txn.commit().await.map_err(|error| {
            let backtrace = Backtrace::capture();
            tracing::error!(error = %error, backtrace = %backtrace, "Transaction commit error");
            ErrorDTO::map_internal_error(error)
        })?;
    } else {
        txn.rollback().await.map_err(|error| {
            let backtrace = Backtrace::capture();
            tracing::error!(error = %error, backtrace = %backtrace, "Transaction rollback error");
            ErrorDTO::map_internal_error(error)
        })?;
    }

    Ok(response)
}
