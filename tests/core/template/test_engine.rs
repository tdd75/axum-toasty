use axum_toasty::core::template::engine::{EmailMessage, greeting, render_email};

#[test]
fn renders_code_and_button() {
    let html = render_email(
        "en",
        &EmailMessage {
            subject: "Subject".into(),
            greeting: greeting("en", Some("Duy")),
            body: "Body text".into(),
            code: Some("123456".into()),
            button: Some("Open".into()),
            link: Some("https://example.com/?a=1".into()),
            footer: "Footer".into(),
            ..Default::default()
        },
    )
    .unwrap();
    assert!(html.contains("Hi Duy,"));
    assert!(html.contains("123456"));
    assert!(html.contains("example.com"));
    assert!(html.contains("Footer"));
}

#[test]
fn omits_empty_parts() {
    let html = render_email("vi", &EmailMessage::default()).unwrap();
    assert!(!html.contains("<a "));
    assert!(!html.contains("letter-spacing"));
}

#[test]
fn greets_without_name() {
    assert_eq!(greeting("vi", None), "Chào bạn,");
    assert_eq!(greeting("en", Some("  ")), "Hi,");
}
