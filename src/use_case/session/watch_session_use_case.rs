use crate::core::broadcast::sessions;
use axum::extract::ws::{Message, WebSocket};
use uuid::Uuid;

pub async fn execute(mut socket: WebSocket, user: Uuid, session: Uuid) {
    let mut events = sessions::subscribe();
    loop {
        tokio::select! {
            event = events.recv() => match event {
                Ok(ids) if ids == (user, session) => {
                    let _ = socket.send(Message::Text("signed_out".into())).await;
                    break;
                }
                Ok(_) => (),
                Err(_) => break,
            },
            message = socket.recv() => if !matches!(message, Some(Ok(m)) if !matches!(m, Message::Close(_))) {break;}
        }
    }
}
