use super::{ForwarderConfig, MessageForwarder, adapter::RedisForwarder};

pub async fn create_forwarder(config: ForwarderConfig) -> eyre::Result<Box<dyn MessageForwarder>> {
    match config {
        ForwarderConfig::Redis { url, channel } => {
            let forwarder = RedisForwarder::new(&url, &channel).await?;
            Ok(Box::new(forwarder) as Box<dyn MessageForwarder>)
        }
    }
}
