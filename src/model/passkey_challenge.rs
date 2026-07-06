use toasty::Model;

/// Server-side state of a pending passkey ceremony.
#[derive(Debug, Model, Clone, Default)]
pub struct PasskeyChallenge {
    #[key]
    #[auto]
    pub id: i32,

    #[unique]
    pub token: String,

    /// Set for registration, empty for sign-in.
    pub user_id: Option<i32>,
    pub state: String,

    #[index]
    pub expires_at: String,
}
