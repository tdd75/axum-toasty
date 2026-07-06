use axum::{Form, Router, routing::post};
use axum_toasty::util::recaptcha::RecaptchaClient;
use serde_json::{Value, json};
use std::collections::HashMap;

async fn spawn_siteverify(reply: Value) -> String {
    let app = Router::new().route(
        "/siteverify",
        post(move |Form(form): Form<HashMap<String, String>>| {
            let reply = reply.clone();
            async move {
                assert_eq!(form["secret"], "secret");
                assert_eq!(form["response"], "token");
                axum::Json(reply)
            }
        }),
    );
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}/siteverify", listener.local_addr().unwrap());
    tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
    url
}

async fn verify(reply: Value) -> bool {
    let url = spawn_siteverify(reply).await;
    RecaptchaClient::with_url("secret".into(), url)
        .verify("token", "login", None)
        .await
        .unwrap()
}

#[tokio::test]
async fn accepts_human_score_for_matching_action() {
    assert!(verify(json!({ "success": true, "score": 0.9, "action": "login" })).await);
}

#[tokio::test]
async fn rejects_low_score_or_other_action() {
    assert!(!verify(json!({ "success": true, "score": 0.1, "action": "login" })).await);
    assert!(!verify(json!({ "success": true, "score": 0.9, "action": "register" })).await);
    assert!(!verify(json!({ "success": false })).await);
}
