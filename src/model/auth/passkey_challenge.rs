use toasty::Model;
use uuid::Uuid;

/// Server-side state of a pending passkey ceremony.
#[derive(Debug, Model, Clone, Default)]
pub struct PasskeyChallenge {
    #[key]
    #[auto]
    pub id: Uuid,

    #[unique]
    pub token: String,

    /// Set for registration, empty for sign-in.
    pub user_id: Option<Uuid>,
    pub state: String,

    #[index]
    pub expires_at: String,
}
