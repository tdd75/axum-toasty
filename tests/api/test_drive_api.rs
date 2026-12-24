use axum_toasty::core::context::Context;
use reqwest::{Client, StatusCode};
use serde_json::Value;

use crate::setup::{app::TestApp, fixture::login_normal_user};

#[tokio::test]
async fn test_drive_status_before_connecting() {
    let test_app = TestApp::spawn_app().await;
    let mut context = Context::builder(test_app.begin_transaction().await).build();
    let (token, _) = login_normal_user(&mut context).await;
    context.commit().await.unwrap();
    let client = Client::new();

    let status: Value = client
        .get(format!("http://{}/api/v1/drive/", test_app.base_url))
        .bearer_auth(&token)
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(status["connected"], false);

    let transfer = client
        .post(format!(
            "http://{}/api/v1/drive/transfer/",
            test_app.base_url
        ))
        .bearer_auth(&token)
        .json(&serde_json::json!({ "direction": "from_drive" }))
        .send()
        .await
        .unwrap();
    assert!(
        transfer.status().is_client_error() || transfer.status() == StatusCode::SERVICE_UNAVAILABLE
    );
}

#[tokio::test]
async fn test_drive_callback_rejects_a_forged_state() {
    let test_app = TestApp::spawn_app().await;
    let response = Client::new()
        .get(format!(
            "http://{}/api/v1/drive/callback/?code=abc&state=xyz",
            test_app.base_url
        ))
        .header("cookie", "drive_oauth_state=not-sealed")
        .send()
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    assert!(response.text().await.unwrap().contains("drive_error="));
}

mod connected {
    use axum_toasty::{
        core::context::Context, model::drive_account::DriveAccount,
        repository::drive_account_repository, service::drive_service,
    };
    use reqwest::{Client, StatusCode, redirect::Policy};
    use serde_json::{Value, json};
    use uuid::Uuid;

    use crate::setup::{
        app::TestApp,
        fixture::login_normal_user,
        google_mock::{DRIVE_EMAIL, REVOKED},
    };

    fn client() -> Client {
        Client::builder().redirect(Policy::none()).build().unwrap()
    }

    fn url(test_app: &TestApp, path: &str) -> String {
        format!("http://{}/api/v1{path}", test_app.base_url)
    }

    async fn setup() -> (TestApp, String, Uuid) {
        let test_app = TestApp::spawn_app().await;
        let mut context = Context::builder(test_app.begin_transaction().await).build();
        let (token, _) = login_normal_user(&mut context).await;
        let user_id = context.user.as_ref().unwrap().id;
        context.commit().await.unwrap();
        (test_app, token, user_id)
    }

    /// Goes through Google's consent the way the browser would.
    async fn connect(test_app: &TestApp, token: &str) {
        let response = client()
            .get(url(test_app, "/drive/connect/"))
            .bearer_auth(token)
            .send()
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::SEE_OTHER);
        let location = response.headers()["location"].to_str().unwrap().to_string();
        let query = location.split_once('?').unwrap().1;
        let state = form_urlencoded::parse(query.as_bytes())
            .find(|(key, _)| key == "state")
            .unwrap()
            .1
            .into_owned();
        let cookie = response.headers()["set-cookie"]
            .to_str()
            .unwrap()
            .split(';')
            .next()
            .unwrap()
            .to_string();

        let callback = client()
            .get(url(
                test_app,
                &format!("/drive/callback/?code=code&state={state}"),
            ))
            .header("cookie", cookie)
            .send()
            .await
            .unwrap();
        assert_eq!(callback.status(), StatusCode::OK);
        assert!(!callback.text().await.unwrap().contains("drive_error"));
    }

    #[tokio::test]
    async fn test_drive_connect_browse_and_disconnect() {
        let (test_app, token, _) = setup().await;
        // Connecting again only refreshes the stored credentials.
        connect(&test_app, &token).await;
        connect(&test_app, &token).await;

        let status: Value = client()
            .get(url(&test_app, "/drive/"))
            .bearer_auth(&token)
            .send()
            .await
            .unwrap()
            .json()
            .await
            .unwrap();
        assert_eq!(status["connected"], true);
        assert_eq!(status["email"], DRIVE_EMAIL);

        let items: Value = client()
            .get(url(&test_app, "/drive/item/?parent_id=root"))
            .bearer_auth(&token)
            .send()
            .await
            .unwrap()
            .json()
            .await
            .unwrap();
        let names: Vec<_> = items
            .as_array()
            .unwrap()
            .iter()
            .map(|item| item["name"].as_str().unwrap())
            .collect();
        assert_eq!(names, ["Photos", "song.mp3"]);

        // Without a task queue the transfer can't start; a missing folder is caught first.
        let missing_folder = client()
            .post(url(&test_app, "/drive/transfer/"))
            .bearer_auth(&token)
            .json(&json!({ "direction": "to_drive", "folder_id": Uuid::now_v7() }))
            .send()
            .await
            .unwrap();
        assert_eq!(missing_folder.status(), StatusCode::NOT_FOUND);
        let transfer = client()
            .post(url(&test_app, "/drive/transfer/"))
            .bearer_auth(&token)
            .json(&json!({ "direction": "from_drive" }))
            .send()
            .await
            .unwrap();
        assert_eq!(transfer.status(), StatusCode::SERVICE_UNAVAILABLE);

        let deleted = client()
            .delete(url(&test_app, "/drive/"))
            .bearer_auth(&token)
            .send()
            .await
            .unwrap();
        assert_eq!(deleted.status(), StatusCode::NO_CONTENT);
        let status: Value = client()
            .get(url(&test_app, "/drive/"))
            .bearer_auth(&token)
            .send()
            .await
            .unwrap()
            .json()
            .await
            .unwrap();
        assert_eq!(status["connected"], false);
    }

    #[tokio::test]
    async fn test_drive_asks_to_reconnect_once_access_is_revoked() {
        let (test_app, token, user_id) = setup().await;
        let context = Context::builder(test_app.begin_transaction().await).build();
        drive_account_repository::create(
            &context,
            DriveAccount {
                user_id,
                email: DRIVE_EMAIL.to_string(),
                refresh_token: drive_service::seal_token(REVOKED).unwrap(),
                ..Default::default()
            },
        )
        .await
        .unwrap();
        context.commit().await.unwrap();

        let response = client()
            .get(url(&test_app, "/drive/item/"))
            .bearer_auth(&token)
            .send()
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    }
}
