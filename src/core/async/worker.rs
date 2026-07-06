use std::sync::Arc;

use toasty::Db;
use tokio::sync::Semaphore;
use tokio_util::sync::CancellationToken;
use tracing::info;

use crate::core::r#async::messaging::{ConsumerConfig, MessageProducer, create_consumer};
use crate::{
    config::setting::Setting,
    util::{redact_url_credentials, storage::Storage},
};

use super::{ConcreteTaskHandler, cron::init_cron_job};

/// Initialize and run the worker service
pub async fn run(
    setting: Setting,
    db: Db,
    producer: Arc<Box<dyn MessageProducer>>,
    shutdown_token: CancellationToken,
) -> eyre::Result<()> {
    info!("🚀 Starting embedded worker service...");

    // Load consumer configuration from settings
    let consumer_config = setting.to_consumer_config()?;

    info!("Worker configuration loaded:");
    match &consumer_config {
        ConsumerConfig::Redis { url, channels } => {
            info!("  Broker: Redis");
            info!("  URL: {}", url);
            info!("  Channels: {:?}", channels);
        }
    }

    info!("  Worker pool size: {}", setting.messaging.worker_pool_size);
    info!(
        "  Database: {}",
        redact_url_credentials(&setting.database_url)
    );

    let mailer = setting
        .get_mailer()
        .map_err(|e| {
            tracing::warn!("Failed to create mailer: {}", e);
            e
        })
        .ok();
    if mailer.is_some() {
        info!("✓ Mailer initialized ({:?})", setting.mail_provider);
    } else {
        info!("⚠ Mailer not configured (email tasks will fail)");
    }

    // Initialize task handler
    let task_handler = Arc::new(ConcreteTaskHandler::new(
        db,
        producer.clone(),
        mailer,
        setting.s3.as_ref().map(Storage::s3).transpose()?,
    )?);
    info!("✓ Task handler initialized");

    // Initialize worker pool semaphore
    let semaphore = Arc::new(Semaphore::new(setting.messaging.worker_pool_size));
    info!(
        "✓ Worker pool initialized with {} workers",
        setting.messaging.worker_pool_size
    );

    // Initialize Consumer
    let mut consumer = create_consumer(
        consumer_config,
        task_handler.clone(),
        semaphore.clone(),
        producer.clone(),
    )
    .await?;
    info!("✓ {} Consumer initialized", consumer.broker_type());

    // Connect to consumer
    consumer.connect().await?;
    info!("✓ Connected to {} consumer", consumer.broker_type());

    let mut scheduler = init_cron_job(producer.clone()).await?;

    info!("🎯 Embedded worker is ready and consuming messages...");

    // Start consuming messages
    let mut consumer_result = Ok(());
    tokio::select! {
        result = consumer.consume() => {
            match result {
                Ok(_) => info!("Consumer stopped"),
                Err(e) => {
                    tracing::error!("Consumer error: {}", e);
                    consumer_result = Err(e);
                }
            }
        }
        _ = shutdown_token.cancelled() => {
            info!("Shutting down worker...");
        }
    }

    // Cleanup
    consumer.close().await?;
    info!("✓ Consumer connection closed");
    scheduler.shutdown().await?;
    info!("✓ Scheduler stopped");
    info!("👋 Worker shutdown complete");

    consumer_result
}
