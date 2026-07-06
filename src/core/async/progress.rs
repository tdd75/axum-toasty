use serde::{Deserialize, Serialize};
use serde_json::Value;
use utoipa::ToSchema;

use crate::core::{
    r#async::messaging::MessageProducer, broadcast::websocket::BroadcastMessage,
    caching::cache_task_status,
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
    pub user_id: i32,
    pub percent: u8,
    pub status: TaskStatus,
    pub message: String,
    pub result: Option<Value>,
}

/// Publishes progress of a long-running task to its WebSocket subscribers.
pub struct ProgressReporter<'a> {
    producer: &'a dyn MessageProducer,
    redis_url: Option<String>,
    task_id: String,
    user_id: i32,
}

impl<'a> ProgressReporter<'a> {
    /// `redis_url` caches the latest state so late subscribers still receive it.
    pub fn new(
        producer: &'a dyn MessageProducer,
        redis_url: Option<String>,
        task_id: String,
        user_id: i32,
    ) -> Self {
        Self {
            producer,
            redis_url,
            task_id,
            user_id,
        }
    }

    pub async fn report(&self, percent: u8, message: String) -> eyre::Result<()> {
        self.send(percent.min(99), TaskStatus::Running, message, None)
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
