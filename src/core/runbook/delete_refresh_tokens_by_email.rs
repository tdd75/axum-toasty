use async_trait::async_trait;

use crate::{
    config::setting::Setting,
    core::context::Context,
    repository::{
        auth::refresh_token_repository::{self, RefreshTokenSearchParams},
        user_repository,
    },
};

use super::{Runbook, RunbookError, RunbookExecutionResult, RunbookMetadata};

const RUNBOOK_NAME: &str = "delete-refresh-tokens-by-email";

pub struct DeleteRefreshTokensByEmail;

#[async_trait]
impl Runbook for DeleteRefreshTokensByEmail {
    fn metadata(&self) -> RunbookMetadata {
        RunbookMetadata {
            name: RUNBOOK_NAME,
            description: "Delete every refresh token owned by the user with the provided email",
            usage: "runbook run delete-refresh-tokens-by-email --email user@example.com",
        }
    }

    async fn run(
        &self,
        _setting: &Setting,
        context: &Context,
        args: &[String],
    ) -> Result<RunbookExecutionResult, RunbookError> {
        let email = parse_email_arg(args)?;
        delete_refresh_tokens_by_email(context, &email).await
    }
}

fn parse_email_arg(args: &[String]) -> Result<String, RunbookError> {
    let mut args = args.iter();

    while let Some(arg) = args.next() {
        if arg == "--email" {
            let email = args
                .next()
                .ok_or_else(|| RunbookError::bad_request("Missing value for --email"))?;
            return Ok(email.to_string());
        }
    }

    Err(RunbookError::bad_request(
        "Missing required argument: --email <user@example.com>",
    ))
}

async fn delete_refresh_tokens_by_email(
    context: &Context,
    email: &str,
) -> Result<RunbookExecutionResult, RunbookError> {
    let user = user_repository::find_by_email(context, email)
        .await
        .map_err(RunbookError::internal_error)?
        .ok_or_else(|| RunbookError::not_found(format!("User not found for email: {email}")))?;

    let (_, deleted_count) = refresh_token_repository::search(
        context,
        &RefreshTokenSearchParams {
            user_id: Some(user.id),
            ..Default::default()
        },
    )
    .await
    .map_err(RunbookError::internal_error)?;

    refresh_token_repository::delete_by_user_id(context, user.id)
        .await
        .map_err(RunbookError::internal_error)?;
    crate::repository::auth::user_session_repository::delete_by_user_id(context, user.id)
        .await
        .map_err(RunbookError::internal_error)?;

    Ok(RunbookExecutionResult::new(
        RUNBOOK_NAME,
        format!("Deleted {deleted_count} refresh token(s) for user '{email}'"),
    ))
}
