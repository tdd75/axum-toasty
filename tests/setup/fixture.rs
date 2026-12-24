use axum_toasty::{
    core::context::Context, repository::user_repository, service::auth::session_service,
    util::auth::password::hash_password_string,
};
use uuid::Uuid;

pub async fn login_normal_user(context: &mut Context) -> (String, String) {
    let hashed_password = hash_password_string("user_password").await.unwrap();
    let user = axum_toasty::model::user::User {
        email_verified_at: Some("2026-01-01T00:00:00Z".to_string()),
        google_linked_at: None,
        disabled_at: None,
        storage_quota_bytes: None,
        avatar: None,
        email: "user@example.com".to_string(),
        password: hashed_password,
        role: "User".to_string(),
        first_name: Some("Normal".to_string()),
        last_name: Some("User".to_string()),
        display_name: None,
        phone: None,
        id: Uuid::nil(),
        created_at: None,
        updated_at: None,
        created_user_id: None,
        updated_user_id: None,
        password_reset_tokens: toasty::Deferred::default(),
        refresh_tokens: toasty::Deferred::default(),
    };
    let user = user_repository::create(context, user).await.unwrap();
    context.user = Some(user.clone());
    let (access_token, refresh_token) = session_service::generate_token_pair(user.id, true)
        .await
        .unwrap();
    (access_token, refresh_token)
}

#[allow(dead_code)]
pub async fn login_admin_user(context: &mut Context) -> (String, String) {
    let hashed_password = hash_password_string("admin_password").await.unwrap();
    let user = axum_toasty::model::user::User {
        email_verified_at: Some("2026-01-01T00:00:00Z".to_string()),
        google_linked_at: None,
        disabled_at: None,
        storage_quota_bytes: None,
        avatar: None,
        email: "admin@example.com".to_string(),
        password: hashed_password,
        role: "admin".to_string(),
        first_name: Some("Admin".to_string()),
        last_name: Some("User".to_string()),
        display_name: None,
        phone: None,
        id: Uuid::nil(),
        created_at: None,
        updated_at: None,
        created_user_id: None,
        updated_user_id: None,
        password_reset_tokens: toasty::Deferred::default(),
        refresh_tokens: toasty::Deferred::default(),
    };
    let user = user_repository::create(context, user).await.unwrap();
    context.user = Some(user.clone());
    let (access_token, refresh_token) = session_service::generate_token_pair(user.id, true)
        .await
        .unwrap();
    (access_token, refresh_token)
}

/// Registers through the API, confirms the email in the database, then signs in.
/// Returns the login response, which carries the token pair and auth cookies.
#[allow(dead_code)]
pub async fn sign_up(
    test_app: &crate::setup::app::TestApp,
    payload: &serde_json::Value,
) -> reqwest::Response {
    let client = reqwest::Client::new();
    let registered = client
        .post(format!(
            "http://{}/api/v1/auth/register/",
            test_app.base_url
        ))
        .json(payload)
        .send()
        .await
        .unwrap();
    assert_eq!(registered.status(), reqwest::StatusCode::ACCEPTED);

    let email = payload["email"].as_str().unwrap();
    let context = Context::builder(test_app.begin_transaction().await).build();
    let mut user = user_repository::find_by_email(&context, email)
        .await
        .unwrap()
        .unwrap();
    user.email_verified_at = Some("2026-01-01T00:00:00Z".to_string());
    user_repository::update(&context, user).await.unwrap();
    context.commit().await.unwrap();

    client
        .post(format!("http://{}/api/v1/auth/login/", test_app.base_url))
        .json(&serde_json::json!({ "email": email, "password": payload["password"] }))
        .send()
        .await
        .unwrap()
}

/// Creates a user through the admin use case and marks the email confirmed, ready to sign in.
#[allow(dead_code)]
pub async fn create_verified_user(
    context: &Context,
    dto: axum_toasty::dto::user_dto::UserCreateDTO,
) -> Result<
    axum_toasty::core::dto::response_dto::ResponseDTO<axum_toasty::dto::user_dto::UserDTO>,
    axum_toasty::core::dto::error_dto::ErrorDTO,
> {
    let response = axum_toasty::use_case::user::create_user_use_case::execute(context, dto).await?;
    let mut user = user_repository::find_by_id(context, response.data.id)
        .await
        .unwrap()
        .unwrap();
    user.email_verified_at = Some("2026-01-01T00:00:00Z".to_string());
    user_repository::update(context, user).await.unwrap();
    Ok(response)
}
