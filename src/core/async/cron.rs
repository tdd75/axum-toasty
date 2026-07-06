use std::sync::Arc;
use tokio_cron_scheduler::{Job, JobScheduler};

use crate::config::setting::{MessageType, Setting};
use crate::core::r#async::messaging::MessageProducer;

use super::{TaskType, publish_task};

/// Creates a cron job that publishes a task to the message broker
fn create_job_with_task<C, F, Fut>(
    schedule: &str,
    context: C,
    producer: Arc<Box<dyn MessageProducer>>,
    task_fn: F,
) -> Result<Job, eyre::Report>
where
    C: Send + Sync + Clone + 'static,
    F: Fn(C, Arc<Box<dyn MessageProducer>>) -> Fut + Send + Sync + 'static + Clone,
    Fut: std::future::Future<Output = Result<(), eyre::Report>> + Send + 'static,
{
    Ok(Job::new_async(schedule, move |uuid, mut l| {
        let producer = producer.clone();
        let context = context.clone();
        let task_fn = task_fn.clone();
        Box::pin(async move {
            let next_tick = l.next_tick_for_job(uuid).await;
            match next_tick {
                Ok(Some(ts)) => {
                    tracing::info!("Executing scheduled job at {}", ts.to_rfc3339());

                    if let Err(e) = task_fn(context, producer).await {
                        tracing::error!("Failed to execute job: {}", e);
                    } else {
                        tracing::info!("✓ Job executed successfully");
                    }
                }
                _ => tracing::warn!("Could not get next tick for job"),
            }
        })
    })?)
}

pub async fn init_cron_job(
    producer: Arc<Box<dyn MessageProducer>>,
) -> Result<JobScheduler, eyre::Report> {
    tracing::info!("Initializing cron jobs with message broker...");
    let sched = JobScheduler::new().await?;

    // Clean expired tokens every hour
    let cleanup_job = create_job_with_task(
        "0 0 * * * *", // Every hour at minute 0
        (),
        producer.clone(),
        |(), producer| async move {
            publish_task(
                producer.as_ref().as_ref(),
                TaskType::CleanupExpiredToken,
                Some(MessageType::Tasks.as_ref()),
            )
            .await
            .map_err(|e| eyre::eyre!("Failed to publish cleanup job: {:?}", e))
        },
    )?;
    sched.add(cleanup_job).await?;

    // Remove unattached uploads every hour
    let upload_cleanup_job = create_job_with_task(
        "0 30 * * * *", // Every hour at minute 30
        (),
        producer.clone(),
        |(), producer| async move {
            publish_task(
                producer.as_ref().as_ref(),
                TaskType::CleanupPendingUploads,
                Some(MessageType::Tasks.as_ref()),
            )
            .await
            .map_err(|e| eyre::eyre!("Failed to publish upload cleanup job: {:?}", e))
        },
    )?;
    sched.add(upload_cleanup_job).await?;

    // Back up the database daily at 03:00 Vietnam time (20:00 UTC)
    if Setting::new().backup_s3().is_some() {
        let backup_job = create_job_with_task(
            "0 0 20 * * *",
            (),
            producer.clone(),
            |(), producer| async move {
                publish_task(
                    producer.as_ref().as_ref(),
                    TaskType::BackupDatabase,
                    Some(MessageType::Tasks.as_ref()),
                )
                .await
                .map_err(|e| eyre::eyre!("Failed to publish backup job: {:?}", e))
            },
        )?;
        sched.add(backup_job).await?;
    }

    // Start the scheduler
    sched.start().await?;
    tracing::info!("✓ Cron scheduler started");

    Ok(sched)
}
