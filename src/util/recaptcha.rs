use serde::Deserialize;

const VERIFY_URL: &str = "https://www.google.com/recaptcha/api/siteverify";
/// Google suggests 0.5 as a starting threshold for v3 scores.
pub const MIN_SCORE: f64 = 0.5;

#[derive(Debug, Deserialize)]
struct VerifyResponse {
    success: bool,
    #[serde(default)]
    score: f64,
    #[serde(default)]
    action: String,
}

#[derive(Clone, Debug)]
pub struct RecaptchaClient {
    http: reqwest::Client,
    secret: String,
    url: String,
}

impl RecaptchaClient {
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

    /// True when Google accepts the token for this action with a human-like score.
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
        let response: VerifyResponse = self
            .http
            .post(&self.url)
            .form(&form)
            .send()
            .await?
            .error_for_status()?
            .json()
            .await?;
        Ok(response.success && response.action == action && response.score >= MIN_SCORE)
    }
}
