use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;
use webauthn_rs::prelude::{
    CreationChallengeResponse, PublicKeyCredential, RegisterPublicKeyCredential,
    RequestChallengeResponse,
};

use crate::model::auth::passkey::Passkey;

#[derive(Debug, Serialize, ToSchema)]
pub struct PasskeyRegistrationOptionsDTO {
    /// Sent back with the credential to finish the ceremony.
    pub token: String,
    /// `navigator.credentials.create()` options.
    #[schema(value_type = Object)]
    pub options: CreationChallengeResponse,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct FinishPasskeyRegistrationDTO {
    pub token: String,
    pub name: Option<String>,
    #[schema(value_type = Object)]
    pub credential: RegisterPublicKeyCredential,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct PasskeyLoginOptionsDTO {
    pub token: String,
    /// `navigator.credentials.get()` options.
    #[schema(value_type = Object)]
    pub options: RequestChallengeResponse,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct FinishPasskeyLoginDTO {
    pub token: String,
    #[schema(value_type = Object)]
    pub credential: PublicKeyCredential,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct PasskeyDTO {
    pub id: Uuid,
    pub name: String,
    pub created_at: String,
    pub last_used_at: Option<String>,
}

impl From<Passkey> for PasskeyDTO {
    fn from(passkey: Passkey) -> Self {
        Self {
            id: passkey.id,
            name: passkey.name,
            created_at: passkey.created_at,
            last_used_at: passkey.last_used_at,
        }
    }
}
