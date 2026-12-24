use eyre::{Result, eyre};
use serde::Deserialize;

const AUTHORIZE_URL: &str = "https://accounts.google.com/o/oauth2/v2/auth";
const TOKEN_URL: &str = "https://oauth2.googleapis.com/token";
const USERINFO_URL: &str = "https://openidconnect.googleapis.com/v1/userinfo";

#[derive(Debug, Clone, Deserialize)]
pub struct GoogleProfile {
    pub email: String,
    #[serde(default)]
    pub email_verified: bool,
    pub given_name: Option<String>,
    pub family_name: Option<String>,
    pub picture: Option<String>,
}

pub fn authorize_url(client_id: &str, redirect_uri: &str, state: &str) -> String {
    let query = form_urlencoded::Serializer::new(String::new())
        .append_pair("client_id", client_id)
        .append_pair("redirect_uri", redirect_uri)
        .append_pair("response_type", "code")
        .append_pair("scope", "openid email profile")
        .append_pair("state", state)
        .append_pair("prompt", "select_account")
        .finish();
    format!("{AUTHORIZE_URL}?{query}")
}

/// Exchanges an authorization code and reads the signed-in Google profile. `api_url` replaces
/// Google's hosts when set.
pub async fn fetch_profile(
    api_url: Option<&str>,
    client_id: &str,
    client_secret: &str,
    redirect_uri: &str,
    code: &str,
) -> Result<GoogleProfile> {
    #[derive(Deserialize)]
    struct Token {
        access_token: String,
    }

    let body = form_urlencoded::Serializer::new(String::new())
        .append_pair("code", code)
        .append_pair("client_id", client_id)
        .append_pair("client_secret", client_secret)
        .append_pair("redirect_uri", redirect_uri)
        .append_pair("grant_type", "authorization_code")
        .finish();
    let (token_url, userinfo_url) = match api_url {
        Some(base) => (format!("{base}/token"), format!("{base}/userinfo")),
        None => (TOKEN_URL.to_string(), USERINFO_URL.to_string()),
    };
    let client = reqwest::Client::new();
    let token: Token = client
        .post(token_url)
        .header("content-type", "application/x-www-form-urlencoded")
        .body(body)
        .send()
        .await?
        .error_for_status()
        .map_err(|e| eyre!("Google token exchange failed: {e}"))?
        .json()
        .await?;
    Ok(client
        .get(userinfo_url)
        .bearer_auth(token.access_token)
        .send()
        .await?
        .error_for_status()
        .map_err(|e| eyre!("Google userinfo failed: {e}"))?
        .json()
        .await?)
}
