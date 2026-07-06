use crate::{
    config::app::AppState,
    core::{context::Context, dto::error_dto::ErrorDTO},
    model::user::User,
};
use std::backtrace::Backtrace;

pub trait TransactionError: std::fmt::Display + std::fmt::Debug + Send {
    fn is_server_error(&self) -> bool;
}

impl TransactionError for ErrorDTO {
    fn is_server_error(&self) -> bool {
        self.status.is_server_error()
    }
}

/// Helper function to execute a use case with context
pub async fn new_transaction<T, F, E>(
    app_state: &AppState,
    current_user: Option<User>,
    locale: Option<String>,
    use_case_fn: F,
) -> Result<T, E>
where
    T: Send,
    E: TransactionError + From<eyre::Report>,
    F: FnOnce(
            &Context,
        )
            -> std::pin::Pin<Box<dyn std::future::Future<Output = Result<T, E>> + Send + '_>>
        + Send,
{
    let txn = app_state.db.begin_transaction().await.map_err(|error| {
        let backtrace = Backtrace::capture();
        tracing::error!(
            error = %error,
            backtrace = %backtrace,
            "Failed to begin transaction"
        );
        E::from(eyre::Report::new(error))
    })?;

    let producer = app_state.producer.clone();
    let mut context_builder = Context::builder(txn.clone());
    if let Some(locale) = locale {
        context_builder = context_builder.locale(locale);
    }
    if let Some(user) = current_user {
        context_builder = context_builder.user(user);
    }
    if let Some(producer) = producer {
        context_builder = context_builder.producer(producer);
    }
    let context = context_builder.build();

    let result = use_case_fn(&context).await;
    drop(context);

    match result {
        Ok(value) => {
            txn.commit().await.map_err(|error| {
                let backtrace = Backtrace::capture();
                tracing::error!(
                    error = %error,
                    backtrace = %backtrace,
                    "Transaction commit error"
                );
                E::from(eyre::Report::new(error))
            })?;
            Ok(value)
        }
        Err(e) => {
            if let Err(error) = txn.rollback().await {
                tracing::error!(error = %error, "Transaction rollback error");
            }
            if e.is_server_error() {
                let backtrace = Backtrace::capture();
                tracing::error!(
                    error = %e,
                    backtrace = %backtrace,
                    "Transaction error occurred"
                );
            } else {
                tracing::warn!(error = %e, "Transaction rejected");
            }
            Err(e)
        }
    }
}
