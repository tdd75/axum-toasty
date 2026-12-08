use chrono::{Duration, Utc};
use toasty::Db;

use crate::{
    constant::{
        CONFIG_UPLOAD_PENDING_TTL_HOURS, UPLOAD_STATUS_CANCELLED, UPLOAD_STATUS_EXPORTING,
        UPLOAD_STATUS_PENDING,
    },
    core::{context::Context, db::instrumented::InstrumentedDb},
    repository::upload_repository,
    service::system_config_service,
    util::storage::Storage,
};

pub async fn clean_pending_uploads(db: Db, storage: &Storage) -> eyre::Result<()> {
    let txn = InstrumentedDb::from(db).begin_transaction().await?;
    let context = Context::builder(txn).build();

    let ttl_hours = system_config_service::get(&context, CONFIG_UPLOAD_PENDING_TTL_HOURS).await?;
    let created_before = (Utc::now() - Duration::hours(ttl_hours)).to_rfc3339();
    let mut uploads =
        upload_repository::find_stale(&context, UPLOAD_STATUS_PENDING, &created_before).await?;
    // Exports left behind by a crashed worker.
    for status in [UPLOAD_STATUS_EXPORTING, UPLOAD_STATUS_CANCELLED] {
        uploads.extend(upload_repository::find_stale(&context, status, &created_before).await?);
    }

    let mut deleted_keys = Vec::new();
    for upload in uploads {
        match storage.delete(&upload.object_key).await {
            Ok(()) => deleted_keys.push(upload.object_key),
            Err(error) => tracing::warn!("Failed to delete file {}: {}", upload.object_key, error),
        }
    }
    upload_repository::delete_by_object_keys(&context, &deleted_keys).await?;
    context.commit().await?;

    tracing::info!("Cleaned {} pending uploads", deleted_keys.len());
    Ok(())
}
