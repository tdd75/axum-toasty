use async_trait::async_trait;

#[derive(Debug, Clone)]
pub enum ConsumerConfig {
    Redis { url: String, channels: Vec<String> },
}

impl ConsumerConfig {
    pub fn redis(url: String, channels: Vec<String>) -> Self {
        ConsumerConfig::Redis { url, channels }
    }
}

#[async_trait]
pub trait MessageConsumer: Send + Sync {
    async fn connect(&mut self) -> eyre::Result<()>;

    async fn consume(&mut self) -> eyre::Result<()>;

    fn broker_type(&self) -> &str;

    async fn close(&mut self) -> eyre::Result<()> {
        Ok(())
    }
}
