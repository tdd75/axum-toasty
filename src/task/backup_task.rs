use crate::{config::setting::Setting, core::db::backup, util::storage::Storage};

/// Runs the scheduled database backup; a no-op without a backup bucket.
pub async fn backup_database() -> eyre::Result<()> {
    let setting = Setting::new();
    let Some(s3) = setting.backup_s3() else {
        return Ok(());
    };
    let key = backup::backup(
        &setting.database_url,
        &Storage::s3(&s3)?,
        &backup::prefix(&setting.app_url),
    )
    .await?;
    tracing::info!("Database backed up to {key}");
    Ok(())
}
