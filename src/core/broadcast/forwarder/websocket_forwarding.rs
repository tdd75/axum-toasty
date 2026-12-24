use crate::core::broadcast::websocket::{BroadcastMessage, broadcast_to_task, broadcast_to_user};
use tracing::{debug, error};
use uuid::Uuid;

enum WebSocketTarget {
    Task(String),
    User(Uuid),
}

pub async fn forward_message_to_websocket(payload: &str) {
    let broadcast_msg: BroadcastMessage = match serde_json::from_str(payload) {
        Ok(m) => m,
        Err(e) => {
            error!("Failed to parse broadcast message: {}", e);
            return;
        }
    };

    match websocket_target(&broadcast_msg) {
        Some(WebSocketTarget::Task(task_id)) => {
            debug!(
                "Forwarding {} to task {}",
                broadcast_msg.event_type, task_id
            );
            broadcast_to_task(&task_id, broadcast_msg).await;
        }
        Some(WebSocketTarget::User(user_id)) => {
            debug!(
                "Forwarding {} to user {} (backward compatibility)",
                broadcast_msg.event_type, user_id
            );
            broadcast_to_user(user_id, broadcast_msg).await;
        }
        None => {
            error!(
                "Progress message missing task_id or user_id: {:?}",
                broadcast_msg
            );
        }
    }
}

fn websocket_target(message: &BroadcastMessage) -> Option<WebSocketTarget> {
    message
        .data
        .get("task_id")
        .and_then(|value| value.as_str())
        .map(|task_id| WebSocketTarget::Task(task_id.to_string()))
        .or_else(|| {
            message
                .data
                .get("user_id")
                .and_then(|value| value.as_str())
                .and_then(|user_id| Uuid::parse_str(user_id).ok())
                .map(WebSocketTarget::User)
        })
}
