use eyre::{Context, Result};
use redis::{Client, aio::MultiplexedConnection};
use serde::{Serialize, de::DeserializeOwned};

const TASK_STATUS_KEY_PREFIX: &str = "task:status:";
const TASK_STATUS_TTL: i64 = 3600; // 1 hour TTL

/// Helper struct for caching task status in Redis
pub struct TaskStatusCache {
    connection: MultiplexedConnection,
}

impl TaskStatusCache {
    /// Create a new TaskStatusCache
    pub async fn new(redis_url: &str) -> Result<Self> {
        let client = Client::open(redis_url).context("Failed to create Redis client")?;
        let connection = client
            .get_multiplexed_async_connection()
            .await
            .context("Failed to connect to Redis")?;

        Ok(Self { connection })
    }

    /// Cache task status in Redis
    pub async fn cache_status<T>(&mut self, task_id: &str, status_data: &T) -> Result<()>
    where
        T: Serialize,
    {
        let key = format!("{}{}", TASK_STATUS_KEY_PREFIX, task_id);
        let json_str =
            serde_json::to_string(status_data).context("Failed to serialize task status")?;

        let _: () = redis::cmd("SETEX")
            .arg(&key)
            .arg(TASK_STATUS_TTL)
            .arg(&json_str)
            .query_async(&mut self.connection)
            .await
            .context("Failed to cache task status in Redis")?;

        tracing::debug!("Cached task status for task_id: {}", task_id);
        Ok(())
    }

    /// Get cached task status from Redis
    pub async fn get_status<T>(&mut self, task_id: &str) -> Result<Option<T>>
    where
        T: DeserializeOwned,
    {
        use redis::AsyncCommands;

        let key = format!("{}{}", TASK_STATUS_KEY_PREFIX, task_id);

        let json_str: Option<String> = self
            .connection
            .get(&key)
            .await
            .context("Failed to get task status from Redis")?;

        match json_str {
            Some(json) => {
                let status_data =
                    serde_json::from_str(&json).context("Failed to deserialize task status")?;
                tracing::debug!("Retrieved cached task status for task_id: {}", task_id);
                Ok(Some(status_data))
            }
            None => {
                tracing::debug!("No cached task status found for task_id: {}", task_id);
                Ok(None)
            }
        }
    }
}

/// Helper function to cache task status
pub async fn cache_task_status<T>(redis_url: &str, task_id: &str, status_data: &T) -> Result<()>
where
    T: Serialize,
{
    let mut cache = TaskStatusCache::new(redis_url).await?;
    cache.cache_status(task_id, status_data).await
}

/// Helper function to get cached task status
pub async fn get_cached_task_status<T>(redis_url: &str, task_id: &str) -> Result<Option<T>>
where
    T: DeserializeOwned,
{
    let mut cache = TaskStatusCache::new(redis_url).await?;
    cache.get_status(task_id).await
}

/// Cached statuses of several tasks in one round trip, in the order of `task_ids`.
pub async fn get_cached_task_statuses<T>(
    redis_url: &str,
    task_ids: &[String],
) -> Result<Vec<Option<T>>>
where
    T: DeserializeOwned,
{
    if task_ids.is_empty() {
        return Ok(Vec::new());
    }
    let mut cache = TaskStatusCache::new(redis_url).await?;
    let keys: Vec<String> = task_ids
        .iter()
        .map(|id| format!("{}{}", TASK_STATUS_KEY_PREFIX, id))
        .collect();
    let values: Vec<Option<String>> = redis::cmd("MGET")
        .arg(&keys)
        .query_async(&mut cache.connection)
        .await
        .context("Failed to get task statuses from Redis")?;
    Ok(values
        .into_iter()
        .map(|value| value.and_then(|json| serde_json::from_str(&json).ok()))
        .collect())
}

const TASK_CANCEL_KEY_PREFIX: &str = "task:cancel:";

/// Asks a running task to stop; it checks between steps.
pub async fn request_task_cancel(redis_url: &str, task_id: &str) -> Result<()> {
    let mut cache = TaskStatusCache::new(redis_url).await?;
    let _: () = redis::cmd("SETEX")
        .arg(format!("{TASK_CANCEL_KEY_PREFIX}{task_id}"))
        .arg(TASK_STATUS_TTL)
        .arg(1)
        .query_async(&mut cache.connection)
        .await
        .context("Failed to request task cancel in Redis")?;
    Ok(())
}

pub async fn is_task_cancel_requested(redis_url: &str, task_id: &str) -> Result<bool> {
    let mut cache = TaskStatusCache::new(redis_url).await?;
    let exists: bool = redis::cmd("EXISTS")
        .arg(format!("{TASK_CANCEL_KEY_PREFIX}{task_id}"))
        .query_async(&mut cache.connection)
        .await
        .context("Failed to read task cancel from Redis")?;
    Ok(exists)
}

const TASK_ALIVE_KEY_PREFIX: &str = "task:alive:";
/// A running task refreshes this well within the TTL; once it lapses the task's process is gone.
pub const TASK_ALIVE_TTL_SECS: u64 = 30;
/// How long a queued task may wait for a worker before it counts as lost.
pub const TASK_QUEUED_TTL_SECS: u64 = 120;

pub async fn mark_task_alive(redis_url: &str, task_id: &str, ttl_secs: u64) -> Result<()> {
    let mut cache = TaskStatusCache::new(redis_url).await?;
    let _: () = redis::cmd("SETEX")
        .arg(format!("{TASK_ALIVE_KEY_PREFIX}{task_id}"))
        .arg(ttl_secs)
        .arg(1)
        .query_async(&mut cache.connection)
        .await
        .context("Failed to mark task alive in Redis")?;
    Ok(())
}

pub async fn is_task_alive(redis_url: &str, task_id: &str) -> Result<bool> {
    let mut cache = TaskStatusCache::new(redis_url).await?;
    let exists: bool = redis::cmd("EXISTS")
        .arg(format!("{TASK_ALIVE_KEY_PREFIX}{task_id}"))
        .query_async(&mut cache.connection)
        .await
        .context("Failed to read task heartbeat from Redis")?;
    Ok(exists)
}
