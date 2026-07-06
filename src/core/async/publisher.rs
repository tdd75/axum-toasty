use crate::{
    core::r#async::messaging::{MessageProducer, task::TaskEvent as MessagingTaskEvent},
    core::r#async::task::TaskType,
};

pub use crate::core::r#async::messaging::task::TaskPriority;

pub type TaskEvent = MessagingTaskEvent<TaskType>;

pub async fn publish_task(
    producer: &dyn MessageProducer,
    task: TaskType,
    destination: Option<&str>,
) -> eyre::Result<()> {
    let event = TaskEvent::new(task);
    publish_event(producer, &event, destination).await
}

pub async fn publish_task_with_priority(
    producer: &dyn MessageProducer,
    task: TaskType,
    priority: TaskPriority,
    destination: Option<&str>,
) -> eyre::Result<()> {
    let event = TaskEvent::with_priority(task, priority);
    publish_event(producer, &event, destination).await
}

async fn publish_event(
    producer: &dyn MessageProducer,
    event: &TaskEvent,
    destination: Option<&str>,
) -> eyre::Result<()> {
    let event_json = serde_json::to_string(event)
        .map_err(|e| eyre::eyre!("Failed to serialize event: {}", e))?;
    producer.publish_event_json(&event_json, destination).await
}
