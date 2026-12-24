use axum::{Form, Router, http::StatusCode, routing::post};
use axum_toasty::util::auth::turnstile::TurnstileClient;
use serde_json::{Value, json};
use std::collections::HashMap;

async fn spawn_siteverify(status: StatusCode, reply: Value) -> String {
    let app = Router::new().route(
        "/siteverify",
        post(move |Form(form): Form<HashMap<String, String>>| {
            let reply = reply.clone();
            async move {
                assert_eq!(form["secret"], "secret");
                assert_eq!(form["response"], "token");
                (status, axum::Json(reply))
            }
        }),
    );
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}/siteverify", listener.local_addr().unwrap());
    tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
    url
}

async fn verify(reply: Value) -> bool {
    verify_with(StatusCode::OK, reply).await
}

async fn verify_with(status: StatusCode, reply: Value) -> bool {
    let url = spawn_siteverify(status, reply).await;
    TurnstileClient::with_url("secret".into(), url)
        .verify("token", "login", None)
        .await
        .unwrap()
}

#[tokio::test]
async fn accepts_token_for_matching_action() {
    assert!(verify(json!({ "success": true, "action": "login" })).await);
}

#[tokio::test]
async fn rejects_failed_token_or_other_action() {
    assert!(!verify(json!({ "success": true, "action": "register" })).await);
    assert!(!verify(json!({ "success": false })).await);
    assert!(
        !verify_with(
            StatusCode::BAD_REQUEST,
            json!({ "success": false, "error-codes": ["invalid-input-response"] })
        )
        .await
    );
}
