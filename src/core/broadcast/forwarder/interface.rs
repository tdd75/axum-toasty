use async_trait::async_trait;
use tokio::sync::watch;

#[derive(Debug, Clone)]
pub enum ForwarderConfig {
    Redis { url: String, channel: String },
}

impl ForwarderConfig {
    pub fn redis(url: String, channel: String) -> Self {
        ForwarderConfig::Redis { url, channel }
    }
}

pub type ShutdownSignal = watch::Receiver<bool>;

#[async_trait]
pub trait MessageForwarder: Send + Sync {
    async fn start_forwarding(self: Box<Self>, shutdown: ShutdownSignal) -> eyre::Result<()>;
}
