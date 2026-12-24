use chrono::Utc;
use jsonwebtoken::{Algorithm, DecodingKey, EncodingKey, Header, Validation, encode, errors};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Serialize, Deserialize, Clone)]
pub struct Claims {
    pub sub: Uuid,
    pub iat: u64,
    pub exp: u64,
    pub jti: String,
    /// `access` or `refresh`, so one can't stand in for the other.
    pub typ: String,
    /// Signed in without "remember me": cookies end with the browser session.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub session: bool,
    /// The sign-in this token belongs to; signing that device out ends the token at once.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sid: Option<Uuid>,
}

pub const ACCESS_TOKEN: &str = "access";
pub const REFRESH_TOKEN: &str = "refresh";

pub fn encode_token(
    sub: Uuid,
    typ: &str,
    expires_delta: chrono::Duration,
    secret: &str,
) -> errors::Result<String> {
    encode_session_token(sub, typ, expires_delta, secret, false, None)
}

pub fn encode_session_token(
    sub: Uuid,
    typ: &str,
    expires_delta: chrono::Duration,
    secret: &str,
    session: bool,
    sid: Option<Uuid>,
) -> errors::Result<String> {
    let now = Utc::now();
    let claims = Claims {
        sub,
        iat: now.timestamp() as u64,
        exp: (now + expires_delta).timestamp() as u64,
        jti: Uuid::new_v4().to_string(),
        typ: typ.to_string(),
        session,
        sid,
    };
    encode(
        &Header::default(),
        &claims,
        &EncodingKey::from_secret(secret.as_ref())?,
    )
}

pub fn decode_token(token: &str, typ: &str, secret: &str) -> errors::Result<Claims> {
    let claims = jsonwebtoken::decode::<Claims>(
        token,
        &DecodingKey::from_secret(secret.as_ref())?,
        &Validation::new(Algorithm::HS256),
    )?
    .claims;
    if claims.typ != typ {
        return Err(errors::ErrorKind::InvalidToken.into());
    }
    Ok(claims)
}
