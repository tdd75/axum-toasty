use async_trait::async_trait;

use crate::{
    config::setting::Setting,
    core::{context::Context, db::backup},
    util::storage::Storage,
};

use super::{Runbook, RunbookError, RunbookExecutionResult, RunbookMetadata};

pub struct BackupDatabase;
pub struct RestoreDatabase;
pub struct ListBackups;

#[async_trait]
impl Runbook for BackupDatabase {
    fn metadata(&self) -> RunbookMetadata {
        RunbookMetadata {
            name: "backup-db",
            description: "Dump Postgres to the backup bucket and keep the newest 14 dumps",
            usage: "runbook run backup-db",
        }
    }

    async fn run(
        &self,
        setting: &Setting,
        _context: &Context,
        _args: &[String],
    ) -> Result<RunbookExecutionResult, RunbookError> {
        let key = backup::backup(
            &setting.database_url,
            &backup_storage(setting)?,
            &backup::prefix(&setting.app_url),
        )
        .await
        .map_err(RunbookError::internal_error)?;
        Ok(RunbookExecutionResult::new(
            "backup-db",
            format!("Backed up to {key}"),
        ))
    }
}

#[async_trait]
impl Runbook for RestoreDatabase {
    fn metadata(&self) -> RunbookMetadata {
        RunbookMetadata {
            name: "restore-db",
            description: "Replace the database with a backup (the newest unless --key is given)",
            usage: "runbook run restore-db [--key postgres/example.com/20260101-030000.dump]",
        }
    }

    async fn run(
        &self,
        setting: &Setting,
        _context: &Context,
        args: &[String],
    ) -> Result<RunbookExecutionResult, RunbookError> {
        let key = parse_key_arg(args)?;
        let key = backup::restore(
            &setting.database_url,
            &backup_storage(setting)?,
            &backup::prefix(&setting.app_url),
            key.as_deref(),
        )
        .await
        .map_err(RunbookError::internal_error)?;
        Ok(RunbookExecutionResult::new(
            "restore-db",
            format!("Restored {key}"),
        ))
    }
}

#[async_trait]
impl Runbook for ListBackups {
    fn metadata(&self) -> RunbookMetadata {
        RunbookMetadata {
            name: "list-backups",
            description: "List database backups, newest first",
            usage: "runbook run list-backups",
        }
    }

    async fn run(
        &self,
        setting: &Setting,
        _context: &Context,
        _args: &[String],
    ) -> Result<RunbookExecutionResult, RunbookError> {
        let keys = backup::list(&backup_storage(setting)?, &backup::prefix(&setting.app_url))
            .await
            .map_err(RunbookError::internal_error)?;
        Ok(RunbookExecutionResult::new("list-backups", keys.join("\n")))
    }
}

fn backup_storage(setting: &Setting) -> Result<Storage, RunbookError> {
    let s3 = setting.backup_s3().ok_or_else(|| {
        RunbookError::service_unavailable("BACKUP_S3_BUCKET and the S3_* settings must be set")
    })?;
    Storage::s3(&s3).map_err(RunbookError::internal_error)
}

fn parse_key_arg(args: &[String]) -> Result<Option<String>, RunbookError> {
    match args {
        [] => Ok(None),
        [flag, key] if flag == "--key" => Ok(Some(key.clone())),
        _ => Err(RunbookError::bad_request("Usage: restore-db [--key <key>]")),
    }
}
