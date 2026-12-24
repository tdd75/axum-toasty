use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use webauthn_rs::prelude::{Url, Webauthn, WebauthnBuilder};

/// Builds the relying party for the frontend origin; the RP id is its host.
pub fn relying_party(app_url: &str) -> eyre::Result<Webauthn> {
    let origin = Url::parse(app_url)?;
    let rp_id = origin
        .host_str()
        .ok_or_else(|| eyre::eyre!("APP_URL has no host"))?
        .to_string();
    Ok(WebauthnBuilder::new(&rp_id, &origin)?
        .rp_name("Starter")
        .build()?)
}

pub fn encode_credential_id(bytes: &[u8]) -> String {
    URL_SAFE_NO_PAD.encode(bytes)
}
