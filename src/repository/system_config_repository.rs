use eyre::Result;
use toasty::stmt::{List, Query};

use crate::core::context::Context;
use crate::model::system_config::SystemConfig;

pub async fn create(context: &Context, key: &str, value: String) -> Result<SystemConfig> {
    let mut txn = context.txn();
    Ok(SystemConfig::create()
        .key(key)
        .value(value)
        .updated_at(chrono::Utc::now().to_rfc3339())
        .exec(&mut txn)
        .await?)
}

pub async fn find_all(context: &Context) -> Result<Vec<SystemConfig>> {
    let mut txn = context.txn();
    Ok(Query::<List<SystemConfig>>::all().exec(&mut txn).await?)
}

pub async fn find_by_key(context: &Context, key: &str) -> Result<Option<SystemConfig>> {
    let mut txn = context.txn();
    Ok(SystemConfig::filter(SystemConfig::fields().key().eq(key))
        .first()
        .exec(&mut txn)
        .await?)
}

pub async fn update_value(
    context: &Context,
    mut config: SystemConfig,
    value: String,
) -> Result<SystemConfig> {
    let mut txn = context.txn();
    config
        .update()
        .value(value)
        .updated_at(chrono::Utc::now().to_rfc3339())
        .exec(&mut txn)
        .await?;
    Ok(config)
}

pub async fn delete(context: &Context, config: SystemConfig) -> Result<()> {
    let mut txn = context.txn();
    config.delete().exec(&mut txn).await?;
    Ok(())
}
