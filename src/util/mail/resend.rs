use async_trait::async_trait;
use serde_json::json;

use crate::util::mail::mailer::Mailer;

const RESEND_API_URL: &str = "https://api.resend.com";

#[derive(Clone, Debug)]
pub struct ResendClient {
    http: reqwest::Client,
    api_key: String,
    from: String,
    base_url: String,
}

impl ResendClient {
    pub fn new(api_key: String, from: String) -> Self {
        Self::with_base_url(api_key, from, RESEND_API_URL.to_string())
    }

    pub fn with_base_url(api_key: String, from: String, base_url: String) -> Self {
        Self {
            http: reqwest::Client::new(),
            api_key,
            from,
            base_url: base_url.trim_end_matches('/').to_string(),
        }
    }
}

#[async_trait]
impl Mailer for ResendClient {
    async fn send(
        &self,
        to: &str,
        subject: &str,
        text_body: &str,
        html_body: &str,
    ) -> eyre::Result<()> {
        let response = self
            .http
            .post(format!("{}/emails", self.base_url))
            .bearer_auth(&self.api_key)
            .json(&json!({
                "from": self.from,
                "to": [to],
                "subject": subject,
                "text": text_body,
                "html": html_body,
            }))
            .send()
            .await
            .map_err(|e| eyre::eyre!("Failed to reach Resend: {}", e))?;

        let status = response.status();
        if !status.is_success() {
            let body = response.text().await.unwrap_or_default();
            return Err(eyre::eyre!("Resend rejected email ({}): {}", status, body));
        }
        Ok(())
    }
}
