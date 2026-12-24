use std::sync::{Arc, Mutex};
use uuid::Uuid;

use async_trait::async_trait;

use axum_toasty::core::r#async::messaging::MessageProducer;
use axum_toasty::core::r#async::{
    TaskEvent, TaskPriority, TaskType, publish_task, publish_task_with_priority,
};

#[derive(Clone, Default)]
struct MockProducer {
    published_events: Arc<Mutex<Vec<String>>>,
    fail_on_publish: Arc<Mutex<bool>>,
}

impl MockProducer {
    fn published_events(&self) -> Vec<String> {
        self.published_events.lock().unwrap().clone()
    }

    fn set_fail_on_publish(&self, fail: bool) {
        *self.fail_on_publish.lock().unwrap() = fail;
    }
}

#[async_trait]
impl MessageProducer for MockProducer {
    async fn publish_event_json(
        &self,
        event_json: &str,
        _destination: Option<&str>,
    ) -> eyre::Result<()> {
        if *self.fail_on_publish.lock().unwrap() {
            return Err(eyre::eyre!("Mock publish failure"));
        }

        self.published_events
            .lock()
            .unwrap()
            .push(event_json.to_string());
        Ok(())
    }
}

#[tokio::test]
async fn publishes_task_with_default_priority() {
    let producer = MockProducer::default();

    publish_task(&producer, TaskType::CleanupExpiredToken, None)
        .await
        .unwrap();

    let event: TaskEvent = serde_json::from_str(&producer.published_events()[0]).unwrap();
    assert!(matches!(event.task, TaskType::CleanupExpiredToken));
    assert_eq!(event.priority, TaskPriority::Normal);
}

#[tokio::test]
async fn publishes_task_with_custom_priority() {
    let producer = MockProducer::default();

    publish_task_with_priority(
        &producer,
        TaskType::ProcessUserRegistration {
            user_id: Uuid::from_u128(42),
            locale: "en".to_string(),
        },
        TaskPriority::High,
        Some("priority-topic"),
    )
    .await
    .unwrap();

    let event: TaskEvent = serde_json::from_str(&producer.published_events()[0]).unwrap();
    assert_eq!(event.priority, TaskPriority::High);
}

#[tokio::test]
async fn surfaces_publish_errors() {
    let producer = MockProducer::default();
    producer.set_fail_on_publish(true);

    let error = publish_task(&producer, TaskType::CleanupExpiredToken, None)
        .await
        .unwrap_err();
    assert!(error.to_string().contains("Mock publish failure"));
}
