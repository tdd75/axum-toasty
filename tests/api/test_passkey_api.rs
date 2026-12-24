use axum::http::StatusCode;
use axum_toasty::config::setting::Setting;
use reqwest::Client;
use serde_json::{Value, json};
use uuid::Uuid;
use webauthn_authenticator_rs::{WebauthnAuthenticator, prelude::Url, softpasskey::SoftPasskey};
use webauthn_rs::prelude::{
    CreationChallengeResponse, PublicKeyCredential, RequestChallengeResponse,
};

use crate::setup::app::TestApp;

async fn signed_in(test_app: &TestApp) -> (String, Uuid) {
    let login = crate::setup::fixture::sign_up(
        test_app,
        &json!({ "email": "keyholder@example.com", "password": "password123@" }),
    )
    .await;
    let access = login.json::<Value>().await.unwrap()["access"]
        .as_str()
        .unwrap()
        .to_string();
    let profile = Client::new()
        .get(format!("http://{}/api/v1/user/profile/", test_app.base_url))
        .bearer_auth(&access)
        .send()
        .await
        .unwrap()
        .json::<Value>()
        .await
        .unwrap();
    (
        access,
        profile["id"].as_str().unwrap().parse::<Uuid>().unwrap(),
    )
}

#[tokio::test]
async fn test_passkey_register_sign_in_and_delete() {
    let test_app = TestApp::spawn_app().await;
    let base = format!("http://{}", test_app.base_url);
    let origin = Url::parse(&Setting::new().app_url).unwrap();
    let client = Client::new();
    let (access, user_id) = signed_in(&test_app).await;
    let mut authenticator = SoftPasskey::new(true);

    // Register. The software key cannot store resident keys, so relax that one option.
    let start = client
        .post(format!("{base}/api/v1/user/profile/passkeys/options/"))
        .bearer_auth(&access)
        .send()
        .await
        .unwrap()
        .json::<Value>()
        .await
        .unwrap();
    let mut options = start["options"].clone();
    options["publicKey"]["authenticatorSelection"]["requireResidentKey"] = json!(false);
    options["publicKey"]["authenticatorSelection"]["residentKey"] = json!("discouraged");
    let options: CreationChallengeResponse = serde_json::from_value(options).unwrap();
    let credential = authenticator
        .do_registration(origin.clone(), options)
        .unwrap();
    let created = client
        .post(format!("{base}/api/v1/user/profile/passkeys/"))
        .bearer_auth(&access)
        .json(&json!({ "token": start["token"], "name": "Laptop", "credential": credential }))
        .send()
        .await
        .unwrap();
    assert_eq!(created.status(), StatusCode::CREATED);
    let passkey = created.json::<Value>().await.unwrap();
    assert_eq!(passkey["name"], "Laptop");

    // Sign in. A browser finds the key itself and returns its user handle; emulate both.
    let start = client
        .post(format!("{base}/api/v1/auth/passkey/options/"))
        .send()
        .await
        .unwrap()
        .json::<Value>()
        .await
        .unwrap();
    let mut options = start["options"].clone();
    options["publicKey"]["allowCredentials"] =
        json!([{ "type": "public-key", "id": credential.id }]);
    let options: RequestChallengeResponse = serde_json::from_value(options).unwrap();
    let mut assertion: PublicKeyCredential =
        authenticator.do_authentication(origin, options).unwrap();
    assertion.response.user_handle = Some(user_id.as_bytes().to_vec());
    let signed_in = client
        .post(format!("{base}/api/v1/auth/passkey/"))
        .json(&json!({ "token": start["token"], "credential": assertion }))
        .send()
        .await
        .unwrap();
    assert_eq!(signed_in.status(), StatusCode::NO_CONTENT);
    assert_eq!(signed_in.headers().get_all("set-cookie").iter().count(), 2);

    // The same answer cannot be replayed.
    let replay = client
        .post(format!("{base}/api/v1/auth/passkey/"))
        .json(&json!({ "token": start["token"], "credential": assertion }))
        .send()
        .await
        .unwrap();
    assert_eq!(replay.status(), StatusCode::BAD_REQUEST);

    let deleted = client
        .delete(format!(
            "{base}/api/v1/user/profile/passkeys/{}/",
            passkey["id"].as_str().unwrap()
        ))
        .bearer_auth(&access)
        .send()
        .await
        .unwrap();
    assert_eq!(deleted.status(), StatusCode::NO_CONTENT);
    let listed = client
        .get(format!("{base}/api/v1/user/profile/passkeys/"))
        .bearer_auth(&access)
        .send()
        .await
        .unwrap()
        .json::<Value>()
        .await
        .unwrap();
    assert_eq!(listed.as_array().unwrap().len(), 0);
}
