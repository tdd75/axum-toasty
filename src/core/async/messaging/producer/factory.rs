use super::{MessageProducer, ProducerConfig, adapter::RedisProducer};

pub async fn create_producer(config: ProducerConfig) -> eyre::Result<Box<dyn MessageProducer>> {
    match config {
        ProducerConfig::Redis {
            url,
            default_channel,
        } => Ok(Box::new(RedisProducer::new(&url, &default_channel).await?)),
    }
}
