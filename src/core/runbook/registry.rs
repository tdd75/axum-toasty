use toasty::Db;

use crate::{
    config::setting::Setting,
    core::{
        context::Context,
        db::{connection::get_db, instrumented::InstrumentedDb},
    },
};

use super::{
    Runbook, RunbookError, RunbookExecutionResult, RunbookMetadata,
    benchmark_data::{BenchCleanup, BenchSeed},
    database_backup::{BackupDatabase, ListBackups, RestoreDatabase},
    delete_refresh_tokens_by_email::DeleteRefreshTokensByEmail,
    generate_thumbnails::GenerateThumbnails,
    seed_data::SeedData,
};

fn all() -> Vec<Box<dyn Runbook>> {
    vec![
        Box::new(SeedData),
        Box::new(DeleteRefreshTokensByEmail),
        Box::new(GenerateThumbnails),
        Box::new(BackupDatabase),
        Box::new(RestoreDatabase),
        Box::new(ListBackups),
        Box::new(BenchSeed),
        Box::new(BenchCleanup),
    ]
}

pub fn list() -> Vec<RunbookMetadata> {
    all()
        .into_iter()
        .map(|runbook| runbook.metadata())
        .collect()
}

pub async fn run(
    setting: &Setting,
    name: &str,
    args: &[String],
) -> Result<RunbookExecutionResult, RunbookError> {
    let db = get_db(setting)
        .await
        .map_err(RunbookError::internal_error)?;
    run_with_db(setting, db, name, args).await
}

pub async fn run_with_db(
    setting: &Setting,
    db: Db,
    name: &str,
    args: &[String],
) -> Result<RunbookExecutionResult, RunbookError> {
    let txn = InstrumentedDb::from(db)
        .begin_transaction()
        .await
        .map_err(RunbookError::internal_error)?;
    let context = Context::builder(txn).build();

    let result = run_with_context(setting, &context, name, args).await;

    match result {
        Ok(result) => {
            context
                .commit()
                .await
                .map_err(RunbookError::internal_error)?;
            Ok(result)
        }
        Err(error) => {
            if let Err(rollback_error) = context.rollback().await {
                tracing::error!(error = %rollback_error, "Runbook transaction rollback error");
            }
            Err(error)
        }
    }
}

pub async fn run_with_context(
    setting: &Setting,
    context: &Context,
    name: &str,
    args: &[String],
) -> Result<RunbookExecutionResult, RunbookError> {
    let runbook = all()
        .into_iter()
        .find(|runbook| runbook.metadata().name == name)
        .ok_or_else(|| RunbookError::not_found(format!("Unknown runbook: {name}")))?;

    runbook.run(setting, context, args).await
}
