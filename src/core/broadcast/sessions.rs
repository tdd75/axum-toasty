//! Notify all open tabs for the revoked session on this server.
use std::sync::LazyLock;
use tokio::sync::broadcast;
use uuid::Uuid;

static REVOCATIONS: LazyLock<broadcast::Sender<(Uuid, Uuid)>> =
    LazyLock::new(|| broadcast::channel(256).0);

pub fn subscribe() -> broadcast::Receiver<(Uuid, Uuid)> {
    REVOCATIONS.subscribe()
}

pub fn sign_out(user: Uuid, sessions: &[Uuid]) {
    for &id in sessions {
        let _ = REVOCATIONS.send((user, id));
    }
}
