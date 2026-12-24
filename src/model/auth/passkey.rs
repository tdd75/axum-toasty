use toasty::Model;
use uuid::Uuid;

#[derive(Debug, Model, Clone, Default)]
pub struct Passkey {
    #[key]
    #[auto]
    pub id: Uuid,

    #[index]
    pub user_id: Uuid,

    /// WebAuthn user handle the authenticator stores; the same for all of a user's passkeys.
    pub user_handle: Uuid,

    /// Base64url credential id, used to find the key at sign-in.
    #[unique]
    pub credential_id: String,

    pub name: String,
    /// Serialized `webauthn_rs::prelude::Passkey`.
    pub credential: String,
    pub created_at: String,
    pub last_used_at: Option<String>,
}
