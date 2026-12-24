use axum::http::StatusCode;
use futures::StreamExt;
use reqwest::Client;
use serde_json::{Value, json};

use crate::setup::app::TestApp;

async fn login(base: &str, user_agent: &str, country: &str) -> String {
    Client::new()
        .post(format!("{base}/api/v1/auth/login/"))
        .header("user-agent", user_agent)
        .header("cf-ipcountry", country)
        .header("cf-ipcity", "Hanoi")
        .json(&json!({ "email": "devices@example.com", "password": "password123@" }))
        .send()
        .await
        .unwrap()
        .json::<Value>()
        .await
        .unwrap()["access"]
        .as_str()
        .unwrap()
        .to_string()
}

async fn sessions(base: &str, access: &str) -> reqwest::Response {
    Client::new()
        .get(format!("{base}/api/v1/user/profile/sessions/"))
        .bearer_auth(access)
        .send()
        .await
        .unwrap()
}

#[tokio::test]
async fn test_session_list_and_sign_out() {
    let test_app = TestApp::spawn_app().await;
    let base = format!("http://{}", test_app.base_url);
    let client = Client::new();
    crate::setup::fixture::sign_up(
        &test_app,
        &json!({ "email": "devices@example.com", "password": "password123@" }),
    )
    .await;
    let laptop = login(&base, "Laptop browser", "VN").await;
    let phone = login(&base, "Phone browser", "SG").await;

    // The sign-up's own login, the laptop and the phone; the laptop sees itself as current.
    let listed = sessions(&base, &laptop)
        .await
        .json::<Value>()
        .await
        .unwrap();
    let listed = listed.as_array().unwrap();
    assert_eq!(listed.len(), 3);
    let current: Vec<&Value> = listed.iter().filter(|s| s["current"] == true).collect();
    assert_eq!(current.len(), 1);
    assert_eq!(current[0]["device_info"], "Laptop browser");
    assert_eq!(current[0]["country"], "VN");
    assert_eq!(current[0]["city"], "Hanoi");

    // Signing the phone out ends its access token at once.
    let phone_id = listed
        .iter()
        .find(|s| s["device_info"] == "Phone browser")
        .unwrap()["id"]
        .as_str()
        .unwrap()
        .to_string();
    let (mut socket, _) = tokio_tungstenite::connect_async(format!(
        "ws://{}/ws/v1/session/?token={phone}",
        test_app.base_url
    ))
    .await
    .unwrap();
    let deleted = client
        .delete(format!("{base}/api/v1/user/profile/sessions/{phone_id}/"))
        .bearer_auth(&laptop)
        .send()
        .await
        .unwrap();
    assert_eq!(deleted.status(), StatusCode::NO_CONTENT);
    let event = tokio::time::timeout(std::time::Duration::from_secs(3), socket.next())
        .await
        .unwrap()
        .unwrap()
        .unwrap();
    assert_eq!(event.into_text().unwrap(), "signed_out");
    assert_eq!(
        sessions(&base, &phone).await.status(),
        StatusCode::UNAUTHORIZED
    );

    // Signing out the others leaves only the laptop.
    let others = client
        .post(format!(
            "{base}/api/v1/user/profile/sessions/sign-out-others/"
        ))
        .bearer_auth(&laptop)
        .send()
        .await
        .unwrap();
    assert_eq!(others.status(), StatusCode::NO_CONTENT);
    let listed = sessions(&base, &laptop)
        .await
        .json::<Value>()
        .await
        .unwrap();
    assert_eq!(listed.as_array().unwrap().len(), 1);
}
