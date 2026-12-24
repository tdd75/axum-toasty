use async_trait::async_trait;

use crate::util::mail::smtp::SmtpClient;

#[async_trait]
pub trait Mailer: Send + Sync {
    async fn send(
        &self,
        to: &str,
        subject: &str,
        text_body: &str,
        html_body: &str,
    ) -> eyre::Result<()>;
}

#[async_trait]
impl Mailer for SmtpClient {
    async fn send(
        &self,
        to: &str,
        subject: &str,
        text_body: &str,
        html_body: &str,
    ) -> eyre::Result<()> {
        self.send_multipart_mail(to, subject, text_body.to_string(), html_body.to_string())
            .await
    }
}
