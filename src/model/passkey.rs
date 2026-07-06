use toasty::Model;

#[derive(Debug, Model, Clone, Default)]
pub struct Passkey {
    #[key]
    #[auto]
    pub id: i32,

    #[index]
    pub user_id: i32,

    /// Base64url credential id, used to find the key at sign-in.
    #[unique]
    pub credential_id: String,

    pub name: String,
    /// Serialized `webauthn_rs::prelude::Passkey`.
    pub credential: String,
    pub created_at: String,
    pub last_used_at: Option<String>,
}
