use std::sync::Arc;

use tokio::sync::Semaphore;

use crate::core::r#async::messaging::{MessageProducer, TaskHandler};

use super::{ConsumerConfig, MessageConsumer, adapter::RedisConsumer};

pub async fn create_consumer<T>(
    config: ConsumerConfig,
    task_handler: Arc<dyn TaskHandler<T>>,
    semaphore: Arc<Semaphore>,
    producer: Arc<Box<dyn MessageProducer>>,
) -> eyre::Result<Box<dyn MessageConsumer>>
where
    T: Clone + Send + Sync + serde::Serialize + for<'de> serde::Deserialize<'de> + 'static,
{
    match config {
        ConsumerConfig::Redis { url, channels } => {
            let consumer =
                RedisConsumer::new(&url, &channels, task_handler, semaphore, producer).await?;
            Ok(Box::new(consumer))
        }
    }
}
