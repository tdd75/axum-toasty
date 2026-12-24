use rust_i18n::t;
use tera::{Context, Tera};

const APP_NAME: &str = "Starter";
const MESSAGE_TEMPLATE: &str = include_str!("email/message.html");

/// One plain email: greeting, a line of text, then an optional code or button.
#[derive(Debug, Default)]
pub struct EmailMessage {
    pub subject: String,
    pub greeting: String,
    pub body: String,
    pub code: Option<String>,
    pub button: Option<String>,
    pub link: Option<String>,
    pub note: Option<String>,
    pub footer: String,
}

pub fn greeting(locale: &str, name: Option<&str>) -> String {
    match name.map(str::trim).filter(|n| !n.is_empty()) {
        Some(name) => t!("email.greeting", locale = locale, name = name).to_string(),
        None => t!("email.greeting_anon", locale = locale).to_string(),
    }
}

pub fn render_email(locale: &str, message: &EmailMessage) -> eyre::Result<String> {
    let mut tera = Tera::default();
    tera.add_raw_template("message.html", MESSAGE_TEMPLATE)
        .map_err(|e| eyre::eyre!("Failed to add email template: {e}"))?;

    let mut context = Context::new();
    context.insert("lang", locale);
    context.insert("app_name", APP_NAME);
    context.insert("subject", &message.subject);
    context.insert("greeting", &message.greeting);
    context.insert("body", &message.body);
    context.insert("code", &message.code);
    context.insert("button", &message.button);
    context.insert("link", &message.link);
    context.insert("note", &message.note);
    context.insert("footer", &message.footer);

    tera.render("message.html", &context)
        .map_err(|e| eyre::eyre!("Failed to render email template: {e}"))
}
