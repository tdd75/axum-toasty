use axum::extract::ws::Message;
use axum_toasty::core::broadcast::websocket::{
    BroadcastMessage, broadcast_to_all, broadcast_to_task, broadcast_to_user, clear_registry,
    register_task_websocket, register_user_websocket, unregister_task_websocket,
    unregister_user_websocket,
};
use serde_json::json;
use std::sync::atomic::{AtomicU32, Ordering};
use tokio::sync::mpsc;

use crate::setup::WEBSOCKET_TEST_LOCK;

static TEST_COUNTER: AtomicU32 = AtomicU32::new(0);

fn unique_task_id(prefix: &str) -> String {
    let count = TEST_COUNTER.fetch_add(1, Ordering::SeqCst);
    format!("{}-{}", prefix, count)
}

#[tokio::test]
async fn registers_and_unregisters_task_websocket() {
    let _guard = WEBSOCKET_TEST_LOCK.lock().await;
    clear_registry().await;
    let task_id = unique_task_id("register-test");
    let (tx, mut rx) = mpsc::unbounded_channel();

    register_task_websocket(task_id.clone(), tx).await;
    broadcast_to_task(
        &task_id,
        BroadcastMessage {
            event_type: "registered".to_string(),
            data: json!({}),
        },
    )
    .await;

    assert!(rx.try_recv().is_ok());

    unregister_task_websocket(task_id.clone()).await;
    broadcast_to_task(
        &task_id,
        BroadcastMessage {
            event_type: "unregistered".to_string(),
            data: json!({}),
        },
    )
    .await;

    assert!(rx.try_recv().is_err());
}

#[tokio::test]
async fn broadcasts_to_task() {
    let _guard = WEBSOCKET_TEST_LOCK.lock().await;
    clear_registry().await;
    let task_id = unique_task_id("broadcast-success");
    let (tx, mut rx) = mpsc::unbounded_channel();

    register_task_websocket(task_id.clone(), tx).await;

    broadcast_to_task(
        &task_id,
        BroadcastMessage {
            event_type: "progress".to_string(),
            data: json!({"percent": 50}),
        },
    )
    .await;

    let received = rx.recv().await;
    assert!(matches!(received, Some(Message::Text(_))));

    unregister_task_websocket(task_id).await;
}

#[tokio::test]
async fn ignores_broadcasts_without_connection() {
    let _guard = WEBSOCKET_TEST_LOCK.lock().await;
    clear_registry().await;
    let task_id = unique_task_id("no-connection");

    broadcast_to_task(
        &task_id,
        BroadcastMessage {
            event_type: "progress".to_string(),
            data: json!({"percent": 50}),
        },
    )
    .await;
}

#[tokio::test]
async fn broadcasts_to_all_registered_tasks() {
    let _guard = WEBSOCKET_TEST_LOCK.lock().await;
    clear_registry().await;
    let task_id_a = unique_task_id("broadcast-all-a");
    let task_id_b = unique_task_id("broadcast-all-b");

    let (tx1, mut rx1) = mpsc::unbounded_channel();
    let (tx2, mut rx2) = mpsc::unbounded_channel();

    register_task_websocket(task_id_a.clone(), tx1).await;
    register_task_websocket(task_id_b.clone(), tx2).await;

    broadcast_to_all(BroadcastMessage {
        event_type: "broadcast".to_string(),
        data: json!({"msg": "hello all"}),
    })
    .await;

    assert!(rx1.try_recv().is_ok());
    assert!(rx2.try_recv().is_ok());

    unregister_task_websocket(task_id_a).await;
    unregister_task_websocket(task_id_b).await;
}

#[tokio::test]
async fn user_websocket_compat_functions_use_user_channel() {
    let _guard = WEBSOCKET_TEST_LOCK.lock().await;
    clear_registry().await;
    let user_id = TEST_COUNTER.fetch_add(1, Ordering::SeqCst) as i32 + 10000;
    let (tx, mut rx) = mpsc::unbounded_channel();

    register_user_websocket(user_id, tx).await;
    broadcast_to_user(
        user_id,
        BroadcastMessage {
            event_type: "user_event".to_string(),
            data: json!({"user_id": user_id}),
        },
    )
    .await;

    assert!(rx.try_recv().is_ok());

    unregister_user_websocket(user_id).await;
    broadcast_to_user(
        user_id,
        BroadcastMessage {
            event_type: "user_event_after_unregister".to_string(),
            data: json!({"user_id": user_id}),
        },
    )
    .await;

    assert!(rx.try_recv().is_err());
}

#[test]
fn serializes_broadcast_message() {
    let message = BroadcastMessage {
        event_type: "test".to_string(),
        data: json!({"key": "value"}),
    };

    let json_str = serde_json::to_string(&message).unwrap();
    let parsed: BroadcastMessage = serde_json::from_str(&json_str).unwrap();

    assert_eq!(parsed.event_type, "test");
    assert_eq!(parsed.data["key"], "value");
}
