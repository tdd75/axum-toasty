mod adapter;
mod factory;
mod interface;

pub use factory::create_producer;
pub use interface::{MessageProducer, ProducerConfig};
