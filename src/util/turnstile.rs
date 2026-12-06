use serde::Deserialize;

const VERIFY_URL: &str = "https://challenges.cloudflare.com/turnstile/v0/siteverify";

#[derive(Debug, Deserialize)]
struct VerifyResponse {
    success: bool,
    #[serde(default)]
    action: String,
}

#[derive(Clone, Debug)]
pub struct TurnstileClient {
    http: reqwest::Client,
    secret: String,
    url: String,
}

impl TurnstileClient {
    pub fn new(secret: String) -> Self {
        Self::with_url(secret, VERIFY_URL.to_string())
    }

    pub fn with_url(secret: String, url: String) -> Self {
        Self {
            http: reqwest::Client::new(),
            secret,
            url,
        }
    }

    /// True when Cloudflare accepts the token and it was issued for this action.
    pub async fn verify(
        &self,
        token: &str,
        action: &str,
        remote_ip: Option<&str>,
    ) -> eyre::Result<bool> {
        let mut form = vec![("secret", self.secret.as_str()), ("response", token)];
        if let Some(ip) = remote_ip {
            form.push(("remoteip", ip));
        }
        let response = self.http.post(&self.url).form(&form).send().await?;
        // Rejected tokens come back as 4xx with `success: false`; only 5xx means Cloudflare is down.
        if response.status().is_server_error() {
            eyre::bail!("Turnstile siteverify returned {}", response.status());
        }
        let response: VerifyResponse = response.json().await?;
        Ok(response.success && response.action == action)
    }
}
