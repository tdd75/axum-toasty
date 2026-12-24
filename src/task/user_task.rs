use rust_i18n::t;
use toasty::Db;
use uuid::Uuid;

use crate::{
    config::setting::{MessageType, Setting},
    core::r#async::messaging::MessageProducer,
    core::{
        r#async::{TaskType, publish_task},
        context::Context,
        db::instrumented::InstrumentedDb,
        template::engine::{EmailMessage, greeting, render_email},
    },
    repository::user_repository,
};

pub async fn send_welcome_email(
    db: Db,
    producer: &dyn MessageProducer,
    user_id: Uuid,
    locale: &str,
) -> eyre::Result<()> {
    let txn = InstrumentedDb::from(db).begin_transaction().await?;
    let context = Context::builder(txn).build();
    let user = user_repository::find_by_id(&context, user_id)
        .await
        .map_err(|e| eyre::eyre!("Failed to find user: {}", e))?
        .ok_or_else(|| eyre::eyre!("User not found"))?;
    context.commit().await?;

    let message = EmailMessage {
        subject: t!("email.welcome.subject", locale = locale).to_string(),
        greeting: greeting(locale, user.first_name.as_deref()),
        body: t!("email.welcome.body", locale = locale).to_string(),
        button: Some(t!("email.welcome.button", locale = locale).to_string()),
        link: Some(Setting::new().app_url),
        footer: t!("email.welcome.footer", locale = locale, email = user.email).to_string(),
        ..Default::default()
    };
    let html_body = render_email(locale, &message)?;

    publish_task(
        producer,
        TaskType::SendEmail {
            to: user.email.clone(),
            subject: message.subject,
            text_body: None,
            html_body: Some(html_body),
        },
        Some(MessageType::Emails.as_ref()),
    )
    .await
    .map_err(|e| eyre::eyre!("Failed to publish email task: {}", e))?;

    tracing::info!("Welcome email queued for user_id: {}", user_id);
    Ok(())
}
