use axum_toasty::core::r#async::messaging::{TaskEvent, TaskPriority};

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
struct MockTask {
    name: String,
}

#[test]
fn task_priority_as_score() {
    assert_eq!(TaskPriority::Low.as_score(), 0);
    assert_eq!(TaskPriority::Normal.as_score(), 1);
    assert_eq!(TaskPriority::High.as_score(), 2);
}

#[test]
fn task_priority_default() {
    let priority: TaskPriority = Default::default();
    assert_eq!(priority, TaskPriority::Normal);
}

#[test]
fn task_priority_ordering() {
    assert!(TaskPriority::Low < TaskPriority::Normal);
    assert!(TaskPriority::Normal < TaskPriority::High);
    assert!(TaskPriority::Low < TaskPriority::High);
}

#[test]
fn task_event_new_uses_defaults() {
    let task = MockTask {
        name: "test".to_string(),
    };
    let event = TaskEvent::new(task);

    assert!(!event.id.is_empty());
    assert_eq!(event.retry_count, 0);
    assert_eq!(event.max_retries, 3);
    assert_eq!(event.priority, TaskPriority::Normal);
}

#[test]
fn task_event_with_priority_uses_given_priority() {
    let task = MockTask {
        name: "high-priority".to_string(),
    };
    let event = TaskEvent::with_priority(task, TaskPriority::High);

    assert_eq!(event.priority, TaskPriority::High);
}

#[test]
fn task_event_should_retry_until_max_retries() {
    let task = MockTask {
        name: "retry".to_string(),
    };
    let mut event = TaskEvent::new(task);

    assert!(event.should_retry());

    event.retry_count = 3;
    assert!(!event.should_retry());
}

#[test]
fn task_event_increment_retry_increases_count() {
    let task = MockTask {
        name: "increment".to_string(),
    };
    let mut event = TaskEvent::new(task);

    assert_eq!(event.retry_count, 0);
    event.increment_retry();
    assert_eq!(event.retry_count, 1);
    event.increment_retry();
    assert_eq!(event.retry_count, 2);
}

#[test]
fn task_event_serializes_and_deserializes() {
    let task = MockTask {
        name: "serialize".to_string(),
    };
    let event = TaskEvent::new(task);

    let json = serde_json::to_string(&event).unwrap();
    let parsed: TaskEvent<MockTask> = serde_json::from_str(&json).unwrap();

    assert_eq!(parsed.id, event.id);
    assert_eq!(parsed.task.name, "serialize");
}
