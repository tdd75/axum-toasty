use async_trait::async_trait;
use uuid::Uuid;

use crate::{
    config::setting::Setting, core::context::Context, model::user::User,
    repository::user_repository,
};

use super::{Runbook, RunbookError, RunbookExecutionResult, RunbookMetadata};

pub struct SeedData;

#[async_trait]
impl Runbook for SeedData {
    fn metadata(&self) -> RunbookMetadata {
        RunbookMetadata {
            name: "seed",
            description: "Create the admin account from ADMIN_EMAIL",
            usage: "runbook run seed",
        }
    }

    async fn run(
        &self,
        setting: &Setting,
        context: &Context,
        args: &[String],
    ) -> Result<RunbookExecutionResult, RunbookError> {
        if !args.is_empty() {
            return Err(RunbookError::bad_request(
                "seed does not accept any arguments",
            ));
        }

        let Some(email) = &setting.admin_email else {
            return Err(RunbookError::bad_request("ADMIN_EMAIL must be set"));
        };

        create_admin_if_not_exists(context, email)
            .await
            .map_err(RunbookError::internal_error)?;

        Ok(RunbookExecutionResult::new(
            "seed",
            "Seeded default application data",
        ))
    }
}

async fn create_admin_if_not_exists(context: &Context, email: &str) -> eyre::Result<()> {
    if user_repository::find_by_email(context, email)
        .await?
        .is_some()
    {
        println!(
            "User with email '{}' already exists. Skipping creation.",
            email
        );
        return Ok(());
    }

    let admin = User {
        id: Uuid::nil(),
        email: crate::service::user_service::normalize_email(email),
        // No password: the owner signs in with Google or sets one through forgot password.
        password: String::new(),
        role: "admin".to_string(),
        email_verified_at: None,
        google_linked_at: None,
        disabled_at: None,
        storage_quota_bytes: None,
        first_name: None,
        last_name: None,
        display_name: None,
        phone: None,
        avatar: None,
        created_at: None,
        updated_at: None,
        created_user_id: None,
        updated_user_id: None,
        password_reset_tokens: toasty::Deferred::default(),
        refresh_tokens: toasty::Deferred::default(),
    };
    user_repository::create(context, admin).await?;

    println!("Created new user with email '{}'.", email);
    Ok(())
}
