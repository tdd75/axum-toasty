use std::process::Stdio;

use eyre::{Result, bail, eyre};
use tokio::{io::AsyncWriteExt, process::Command};

use crate::util::storage::Storage;

pub const BACKUP_KEEP: usize = 14;

/// Each app host keeps its own dumps, so environments sharing a bucket stay apart.
pub fn prefix(app_url: &str) -> String {
    let host = reqwest::Url::parse(app_url)
        .ok()
        .and_then(|url| url.host_str().map(str::to_string))
        .unwrap_or_else(|| "default".to_string());
    format!("postgres/{host}/")
}

/// Dumps the database to the backup storage, prunes old dumps, and returns the new key.
pub async fn backup(database_url: &str, storage: &Storage, prefix: &str) -> Result<String> {
    let output = Command::new("pg_dump")
        .args(["--format=custom", "--no-owner", "--no-privileges"])
        .arg(format!("--dbname={database_url}"))
        .stdin(Stdio::null())
        .output()
        .await
        .map_err(|e| eyre!("Failed to run pg_dump: {e}"))?;
    if !output.status.success() {
        bail!(
            "pg_dump failed: {}",
            String::from_utf8_lossy(&output.stderr)
        );
    }

    let key = format!(
        "{prefix}{}.dump",
        chrono::Utc::now().format("%Y%m%d-%H%M%S")
    );
    storage.operator().write(&key, output.stdout).await?;
    prune(storage, prefix, BACKUP_KEEP).await?;
    Ok(key)
}

/// Replaces the database contents with a dump; `None` picks the newest one.
pub async fn restore(
    database_url: &str,
    storage: &Storage,
    prefix: &str,
    key: Option<&str>,
) -> Result<String> {
    let key = match key {
        Some(key) => key.to_string(),
        None => list(storage, prefix)
            .await?
            .into_iter()
            .next()
            .ok_or_else(|| eyre!("No backups found"))?,
    };
    let dump = storage.operator().read(&key).await?.to_vec();

    let mut child = Command::new("pg_restore")
        .args([
            "--clean",
            "--if-exists",
            "--no-owner",
            "--no-privileges",
            "--single-transaction",
        ])
        .arg(format!("--dbname={database_url}"))
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| eyre!("Failed to run pg_restore: {e}"))?;
    let mut stdin = child
        .stdin
        .take()
        .ok_or_else(|| eyre!("pg_restore has no stdin"))?;
    stdin.write_all(&dump).await?;
    drop(stdin);
    let output = child.wait_with_output().await?;
    if !output.status.success() {
        bail!(
            "pg_restore failed: {}",
            String::from_utf8_lossy(&output.stderr)
        );
    }
    Ok(key)
}

/// Backup keys, newest first.
pub async fn list(storage: &Storage, prefix: &str) -> Result<Vec<String>> {
    let mut keys: Vec<String> = storage
        .operator()
        .list(prefix)
        .await?
        .into_iter()
        .map(|entry| entry.path().to_string())
        .filter(|path| path.ends_with(".dump"))
        .collect();
    // Timestamped names sort chronologically.
    keys.sort_unstable_by(|a, b| b.cmp(a));
    Ok(keys)
}

/// Deletes all but the newest `keep` backups.
pub async fn prune(storage: &Storage, prefix: &str, keep: usize) -> Result<()> {
    for key in list(storage, prefix).await?.into_iter().skip(keep) {
        storage.operator().delete(&key).await?;
    }
    Ok(())
}
