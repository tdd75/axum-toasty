use std::time::Duration;
use uuid::Uuid;

use rust_i18n::t;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use utoipa::ToSchema;

use crate::core::{
    r#async::messaging::MessageProducer,
    broadcast::websocket::BroadcastMessage,
    caching::{
        TASK_ALIVE_TTL_SECS, TASK_QUEUED_TTL_SECS, cache_task_status, is_task_alive,
        is_task_cancel_requested, mark_task_alive,
    },
};

pub const TASK_PROGRESS_EVENT: &str = "task_progress";
const BROADCAST_DESTINATION: &str = "broadcasts";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum TaskStatus {
    Running,
    Completed,
    Failed,
}

/// Payload sent to `/ws/v1/task/{task_id}/`.
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct TaskProgress {
    pub task_id: String,
    pub user_id: Uuid,
    pub percent: u8,
    pub status: TaskStatus,
    pub message: String,
    pub result: Option<Value>,
}

/// Returned by [`ProgressReporter::ensure_running`] once the user asked the task to stop.
#[derive(Debug)]
pub struct TaskCancelled;

impl std::fmt::Display for TaskCancelled {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Task was cancelled")
    }
}

impl std::error::Error for TaskCancelled {}

/// Publishes progress of a long-running task to its WebSocket subscribers.
pub struct ProgressReporter<'a> {
    producer: &'a dyn MessageProducer,
    redis_url: Option<String>,
    task_id: String,
    user_id: Uuid,
    _heartbeat: Option<Heartbeat>,
}

/// Stops refreshing the alive mark once the reporter is gone.
struct Heartbeat(tokio::task::JoinHandle<()>);

impl Drop for Heartbeat {
    fn drop(&mut self) {
        self.0.abort();
    }
}

impl<'a> ProgressReporter<'a> {
    /// `redis_url` caches the latest state so late subscribers still receive it.
    pub fn new(
        producer: &'a dyn MessageProducer,
        redis_url: Option<String>,
        task_id: String,
        user_id: Uuid,
    ) -> Self {
        // Lets readers tell a running task from one whose process died, e.g. in a redeploy.
        let heartbeat = redis_url.clone().map(|redis_url| {
            let task_id = task_id.clone();
            Heartbeat(tokio::spawn(async move {
                loop {
                    if let Err(error) =
                        mark_task_alive(&redis_url, &task_id, TASK_ALIVE_TTL_SECS).await
                    {
                        tracing::warn!("Failed to mark task {task_id} alive: {error}");
                    }
                    tokio::time::sleep(Duration::from_secs(TASK_ALIVE_TTL_SECS / 3)).await;
                }
            }))
        });
        Self {
            producer,
            redis_url,
            task_id,
            user_id,
            _heartbeat: heartbeat,
        }
    }

    /// Fails with [`TaskCancelled`] when the user asked the task to stop.
    pub async fn ensure_running(&self) -> eyre::Result<()> {
        let Some(redis_url) = &self.redis_url else {
            return Ok(());
        };
        match is_task_cancel_requested(redis_url, &self.task_id).await {
            Ok(true) => Err(eyre::Report::new(TaskCancelled)),
            Ok(false) => Ok(()),
            Err(error) => {
                tracing::warn!(
                    "Could not check whether task {} was cancelled: {error}",
                    self.task_id
                );
                Ok(())
            }
        }
    }

    pub async fn report(&self, percent: u8, message: String) -> eyre::Result<()> {
        self.send(percent.min(99), TaskStatus::Running, message, None)
            .await
    }

    /// Like [`Self::report`], with partial results the client can show right away.
    pub async fn report_with(
        &self,
        percent: u8,
        message: String,
        result: Value,
    ) -> eyre::Result<()> {
        self.send(percent.min(99), TaskStatus::Running, message, Some(result))
            .await
    }

    pub async fn complete(&self, message: String, result: Value) -> eyre::Result<()> {
        self.send(100, TaskStatus::Completed, message, Some(result))
            .await
    }

    pub async fn fail(&self, message: String) -> eyre::Result<()> {
        self.send(100, TaskStatus::Failed, message, None).await
    }

    async fn send(
        &self,
        percent: u8,
        status: TaskStatus,
        message: String,
        result: Option<Value>,
    ) -> eyre::Result<()> {
        let progress = TaskProgress {
            task_id: self.task_id.clone(),
            user_id: self.user_id,
            percent,
            status,
            message,
            result,
        };
        let broadcast = BroadcastMessage {
            event_type: TASK_PROGRESS_EVENT.to_string(),
            data: serde_json::to_value(&progress)?,
        };

        if let Some(redis_url) = &self.redis_url
            && let Err(error) = cache_task_status(redis_url, &self.task_id, &broadcast).await
        {
            tracing::warn!(
                "Failed to cache progress of task {}: {}",
                self.task_id,
                error
            );
        }
        self.producer
            .publish_event_json(
                &serde_json::to_string(&broadcast)?,
                Some(BROADCAST_DESTINATION),
            )
            .await
    }
}

/// Called when a task is queued, so it is not taken for lost before a worker picks it up.
pub async fn mark_task_queued(redis_url: &str, task_id: &str) {
    if let Err(error) = mark_task_alive(redis_url, task_id, TASK_QUEUED_TTL_SECS).await {
        tracing::warn!("Failed to mark task {task_id} queued: {error}");
    }
}

/// The status of a task with nothing cached: lost when no worker holds it, otherwise unknown yet.
pub async fn uncached_status(
    redis_url: &str,
    task_id: &str,
    user_id: Uuid,
    locale: &str,
) -> Option<BroadcastMessage> {
    if is_task_alive(redis_url, task_id).await.unwrap_or(true) {
        return None;
    }
    let progress = TaskProgress {
        task_id: task_id.to_string(),
        user_id,
        percent: 0,
        status: TaskStatus::Failed,
        message: t!("task.interrupted", locale = locale).to_string(),
        result: None,
    };
    Some(BroadcastMessage {
        event_type: TASK_PROGRESS_EVENT.to_string(),
        data: serde_json::to_value(&progress).ok()?,
    })
}

/// A cached status still `running` without its heartbeat belongs to a task whose process died;
/// it is turned into a failure, and cached as one, so clients stop waiting for it.
pub async fn settle_interrupted(
    redis_url: &str,
    message: BroadcastMessage,
    locale: &str,
) -> BroadcastMessage {
    let Ok(mut progress) = serde_json::from_value::<TaskProgress>(message.data.clone()) else {
        return message;
    };
    if progress.status != TaskStatus::Running
        || is_task_alive(redis_url, &progress.task_id)
            .await
            .unwrap_or(true)
    {
        return message;
    }
    progress.status = TaskStatus::Failed;
    progress.message = t!("task.interrupted", locale = locale).to_string();
    let Ok(data) = serde_json::to_value(&progress) else {
        return message;
    };
    let settled = BroadcastMessage {
        event_type: message.event_type,
        data,
    };
    if let Err(error) = cache_task_status(redis_url, &progress.task_id, &settled).await {
        tracing::warn!(
            "Failed to cache interrupted task {}: {error}",
            progress.task_id
        );
    }
    settled
}
