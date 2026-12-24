use std::sync::{Arc, Mutex};

use axum::{Json, Router, http::HeaderMap, http::StatusCode, routing::post};
use axum_toasty::util::mail::{mailer::Mailer, resend::ResendClient};
use serde_json::Value;

async fn spawn_resend(status: StatusCode) -> (String, Arc<Mutex<Option<(String, Value)>>>) {
    let captured = Arc::new(Mutex::new(None));
    let sink = captured.clone();
    let app = Router::new().route(
        "/emails",
        post(move |headers: HeaderMap, Json(body): Json<Value>| {
            let sink = sink.clone();
            async move {
                let auth = headers["authorization"].to_str().unwrap().to_string();
                *sink.lock().unwrap() = Some((auth, body));
                (status, "{}")
            }
        }),
    );
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
    tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
    (url, captured)
}

#[tokio::test]
async fn sends_email_through_resend_api() {
    let (url, captured) = spawn_resend(StatusCode::OK).await;
    let client =
        ResendClient::with_base_url("re_test".into(), "App <no-reply@example.com>".into(), url);

    client
        .send("user@example.com", "Hello", "text", "<p>html</p>")
        .await
        .unwrap();

    let (auth, body) = captured.lock().unwrap().clone().unwrap();
    assert_eq!(auth, "Bearer re_test");
    assert_eq!(body["from"], "App <no-reply@example.com>");
    assert_eq!(body["to"][0], "user@example.com");
    assert_eq!(body["subject"], "Hello");
    assert_eq!(body["html"], "<p>html</p>");
}

#[tokio::test]
async fn reports_resend_errors() {
    let (url, _) = spawn_resend(StatusCode::UNPROCESSABLE_ENTITY).await;
    let client = ResendClient::with_base_url("re_test".into(), "no-reply@example.com".into(), url);

    let error = client
        .send("user@example.com", "Hello", "text", "<p>html</p>")
        .await
        .unwrap_err();

    assert!(error.to_string().contains("422"));
}
