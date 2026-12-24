mod get_profile_tests {
    use axum::http::StatusCode;
    use reqwest::Client;
    use serde_json::{Value, json};

    use crate::setup::app::TestApp;

    #[tokio::test]
    async fn test_get_profile_api_success() {
        // Arrange - Register a user and get access token
        let test_app = TestApp::spawn_app().await;
        let client = Client::new();
        let register_payload = json!({
            "email": "meuser@example.com",
            "password": "password123@",
            "first_name": "Me",
            "last_name": "User",
            "phone": "+11234567890"
        });

        let register_response = crate::setup::fixture::sign_up(&test_app, &register_payload).await;

        let register_result = register_response.json::<Value>().await.unwrap();
        let access_token = register_result.get("access").unwrap().as_str().unwrap();

        // Act - Get user info with access token
        let response = client
            .get(format!(
                "http://{}/api/v1/user/profile/",
                test_app.base_url.as_str()
            ))
            .header("Authorization", format!("Bearer {}", access_token))
            .send()
            .await
            .unwrap();

        // Assert
        assert_eq!(response.status(), StatusCode::OK);

        let result = response.json::<Value>().await.unwrap();
        assert_eq!(
            result.get("email").unwrap().as_str().unwrap(),
            "meuser@example.com"
        );
        assert_eq!(result.get("first_name").unwrap().as_str().unwrap(), "Me");
        assert_eq!(result.get("last_name").unwrap().as_str().unwrap(), "User");
        assert_eq!(result["has_password"], true);
        assert_eq!(result["google_linked"], false);
        assert_eq!(
            result.get("phone").unwrap().as_str().unwrap(),
            "+11234567890"
        );
        assert!(result.get("id").is_some());
        assert!(result.get("created_at").is_some());
        assert!(result.get("updated_at").is_some());
    }

    #[tokio::test]
    async fn test_get_profile_api_without_auth() {
        // Arrange
        let test_app = TestApp::spawn_app().await;
        let client = Client::new();

        // Act
        let response = client
            .get(format!(
                "http://{}/api/v1/user/profile/",
                test_app.base_url.as_str()
            ))
            .send()
            .await
            .unwrap();

        // Assert
        assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
    }

    #[tokio::test]
    async fn test_profile_display_name_defaults_and_updates() {
        let test_app = TestApp::spawn_app().await;
        let client = Client::new();
        let register_payload = json!({
            "email": "display.name@example.com",
            "password": "password123@"
        });
        let register_response = crate::setup::fixture::sign_up(&test_app, &register_payload).await;
        let register_result = register_response.json::<Value>().await.unwrap();
        let access_token = register_result.get("access").unwrap().as_str().unwrap();
        let url = format!("http://{}/api/v1/user/profile/", test_app.base_url.as_str());

        let profile = client
            .get(&url)
            .header("Authorization", format!("Bearer {}", access_token))
            .send()
            .await
            .unwrap()
            .json::<Value>()
            .await
            .unwrap();
        assert_eq!(profile["display_name"], "display.name");

        for (input, expected) in [("Nick", "Nick"), ("  ", "display.name")] {
            let profile = client
                .patch(&url)
                .header("Authorization", format!("Bearer {}", access_token))
                .json(&json!({ "display_name": input }))
                .send()
                .await
                .unwrap()
                .json::<Value>()
                .await
                .unwrap();
            assert_eq!(profile["display_name"], expected);
        }
    }

    #[tokio::test]
    async fn test_update_profile_api_success_for_authenticated_user() {
        // Arrange - Register a normal user and get access token
        let test_app = TestApp::spawn_app().await;
        let client = Client::new();
        let register_payload = json!({
            "email": "updateprofileuser@example.com",
            "password": "password123@",
            "first_name": "Old",
            "last_name": "Name",
            "phone": "+11111111111"
        });

        let register_response = crate::setup::fixture::sign_up(&test_app, &register_payload).await;

        let register_result = register_response.json::<Value>().await.unwrap();
        let access_token = register_result.get("access").unwrap().as_str().unwrap();

        // Act - Update current user's profile without admin role
        let update_payload = json!({
            "first_name": "New",
            "last_name": "Profile",
            "phone": "+12222222222"
        });
        let response = client
            .patch(format!(
                "http://{}/api/v1/user/profile/",
                test_app.base_url.as_str()
            ))
            .header("Authorization", format!("Bearer {}", access_token))
            .json(&update_payload)
            .send()
            .await
            .unwrap();

        // Assert
        assert_eq!(response.status(), StatusCode::OK);

        let result = response.json::<Value>().await.unwrap();
        assert_eq!(
            result.get("email").unwrap().as_str().unwrap(),
            "updateprofileuser@example.com"
        );
        assert_eq!(result.get("first_name").unwrap().as_str().unwrap(), "New");
        assert_eq!(
            result.get("last_name").unwrap().as_str().unwrap(),
            "Profile"
        );
        assert_eq!(
            result.get("phone").unwrap().as_str().unwrap(),
            "+12222222222"
        );
    }
}

mod change_password_tests {
    use axum::http::StatusCode;
    use reqwest::Client;
    use serde_json::{Value, json};

    use crate::setup::app::TestApp;

    #[tokio::test]
    async fn test_change_password_api_success() {
        // Arrange - Register a user and get access token
        let test_app = TestApp::spawn_app().await;
        let client = Client::new();
        let register_payload = json!({
            "email": "changepassuser@example.com",
            "password": "oldpassword123@",
            "first_name": "Change",
            "last_name": "User"
        });

        let register_response = crate::setup::fixture::sign_up(&test_app, &register_payload).await;

        let register_result = register_response.json::<Value>().await.unwrap();
        let access_token = register_result.get("access").unwrap().as_str().unwrap();

        // Act - Change password with valid old password
        let change_password_payload = json!({
            "old_password": "oldpassword123@",
            "new_password": "newpassword456"
        });

        let response = client
            .post(format!(
                "http://{}/api/v1/auth/change-password/",
                test_app.base_url.as_str()
            ))
            .header("Authorization", format!("Bearer {}", access_token))
            .json(&change_password_payload)
            .send()
            .await
            .unwrap();

        // Assert
        assert_eq!(response.status(), StatusCode::NO_CONTENT);

        // Verify the password was actually changed by trying to login with new password
        let login_payload = json!({
            "email": "changepassuser@example.com",
            "password": "newpassword456"
        });

        let login_response = client
            .post(format!(
                "http://{}/api/v1/auth/login/",
                test_app.base_url.as_str()
            ))
            .json(&login_payload)
            .send()
            .await
            .unwrap();

        assert_eq!(login_response.status(), StatusCode::OK);

        // Verify old password no longer works
        let old_login_payload = json!({
            "email": "changepassuser@example.com",
            "password": "oldpassword123@"
        });

        let old_login_response = client
            .post(format!(
                "http://{}/api/v1/auth/login/",
                test_app.base_url.as_str()
            ))
            .json(&old_login_payload)
            .send()
            .await
            .unwrap();

        assert_eq!(old_login_response.status(), StatusCode::UNAUTHORIZED);
    }

    #[tokio::test]
    async fn test_account_without_password_sets_one_without_old_password() {
        let test_app = TestApp::spawn_app().await;
        let client = Client::new();
        let context =
            axum_toasty::core::context::Context::builder(test_app.begin_transaction().await)
                .build();
        let user = axum_toasty::repository::user_repository::create(
            &context,
            axum_toasty::model::user::User {
                email: "nopass@example.com".to_string(),
                email_verified_at: Some("2026-01-01T00:00:00Z".to_string()),
                ..Default::default()
            },
        )
        .await
        .unwrap();
        context.commit().await.unwrap();
        let (access, _) =
            axum_toasty::service::auth::session_service::generate_token_pair(user.id, true)
                .await
                .unwrap();
        let base = test_app.base_url.as_str();

        let profile = client
            .get(format!("http://{base}/api/v1/user/profile/"))
            .bearer_auth(&access)
            .send()
            .await
            .unwrap()
            .json::<Value>()
            .await
            .unwrap();
        assert_eq!(profile["has_password"], false);

        let response = client
            .post(format!("http://{base}/api/v1/auth/change-password/"))
            .bearer_auth(&access)
            .json(&json!({ "new_password": "firstpassword1@" }))
            .send()
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::NO_CONTENT);

        let login = client
            .post(format!("http://{base}/api/v1/auth/login/"))
            .json(&json!({ "email": "nopass@example.com", "password": "firstpassword1@" }))
            .send()
            .await
            .unwrap();
        assert_eq!(login.status(), StatusCode::OK);
    }

    #[tokio::test]
    async fn test_change_password_api_wrong_old_password() {
        // Arrange - Register a user and get access token
        let test_app = TestApp::spawn_app().await;
        let client = Client::new();
        let register_payload = json!({
            "email": "wrongoldpass@example.com",
            "password": "correctpassword123@",
            "first_name": "Wrong",
            "last_name": "User"
        });

        let register_response = crate::setup::fixture::sign_up(&test_app, &register_payload).await;

        let register_result = register_response.json::<Value>().await.unwrap();
        let access_token = register_result.get("access").unwrap().as_str().unwrap();

        // Act - Try to change password with wrong old password
        let change_password_payload = json!({
            "old_password": "wrongoldpassword",
            "new_password": "newpassword456"
        });

        let response = client
            .post(format!(
                "http://{}/api/v1/auth/change-password/",
                test_app.base_url.as_str()
            ))
            .header("Authorization", format!("Bearer {}", access_token))
            .json(&change_password_payload)
            .send()
            .await
            .unwrap();

        // Assert
        assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    }

    #[tokio::test]
    async fn test_change_password_api_unauthorized() {
        let test_app = TestApp::spawn_app().await;
        let client = Client::new();

        let change_password_payload = json!({
            "old_password": "oldpassword123@",
            "new_password": "newpassword123@"
        });

        let response = client
            .post(format!(
                "http://{}/api/v1/auth/change-password/",
                test_app.base_url.as_str()
            ))
            .json(&change_password_payload)
            .send()
            .await
            .unwrap();

        assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
    }
}

mod login_tests {
    use axum::http::StatusCode;
    use reqwest::Client;
    use serde_json::{Value, json};

    use crate::setup::app::TestApp;
    use axum_toasty::{core::context::Context, dto::user_dto::UserCreateDTO};

    #[tokio::test]
    async fn test_login_api_success() {
        // Arrange
        let test_app = TestApp::spawn_app().await;

        let user_email = async {
            let context = Context::builder(test_app.begin_transaction().await).build();
            let dto = UserCreateDTO {
                email: "test@example.com".to_string(),
                password: "password123@".to_string(),
                first_name: Some("Test".to_string()),
                last_name: Some("User".to_string()),
                phone: Some("+11234567890".to_string()),
                role: None,
            };
            let user = crate::setup::fixture::create_verified_user(&context, dto)
                .await
                .unwrap()
                .data;
            let _: () = context.commit().await?;
            Ok::<std::string::String, eyre::Report>(user.email)
        }
        .await
        .unwrap();

        let client = Client::new();
        let payload = json!({
            "email": user_email,
            "password": "password123@"
        });

        // Act
        let response = client
            .post(format!(
                "http://{}/api/v1/auth/login/",
                test_app.base_url.as_str()
            ))
            .json(&payload)
            .send()
            .await
            .unwrap();

        // Assert
        assert_eq!(response.status(), StatusCode::OK);

        // Check for cookies in headers first (before consuming response with json())
        let cookies: Vec<String> = response
            .headers()
            .get_all("set-cookie")
            .iter()
            .map(|h| h.to_str().unwrap().to_string())
            .collect();

        let result = response.json::<Value>().await.unwrap();
        assert!(!result.get("access").unwrap().as_str().unwrap().is_empty());
        assert!(!result.get("refresh").unwrap().as_str().unwrap().is_empty());

        assert!(
            cookies.len() >= 2,
            "Should have at least 2 cookies (access_token and refresh_token)"
        );
        assert!(
            cookies.iter().any(|c| c.contains("access_token=")),
            "Should have access_token cookie"
        );
        assert!(
            cookies.iter().any(|c| c.contains("refresh_token=")),
            "Should have refresh_token cookie"
        );
        assert!(cookies.iter().all(|c| c.contains("Max-Age=")));
    }

    #[tokio::test]
    async fn test_login_api_without_remember_sets_session_cookies() {
        let test_app = TestApp::spawn_app().await;
        let email = async {
            let context = Context::builder(test_app.begin_transaction().await).build();
            let dto = UserCreateDTO {
                email: "session@example.com".to_string(),
                password: "password123@".to_string(),
                first_name: None,
                last_name: None,
                phone: None,
                role: None,
            };
            let user = crate::setup::fixture::create_verified_user(&context, dto)
                .await
                .unwrap()
                .data;
            let _: () = context.commit().await?;
            Ok::<String, eyre::Report>(user.email)
        }
        .await
        .unwrap();
        let client = Client::new();
        let cookies = |response: &reqwest::Response| -> Vec<String> {
            response
                .headers()
                .get_all("set-cookie")
                .iter()
                .map(|h| h.to_str().unwrap().to_string())
                .collect()
        };

        let login = client
            .post(format!("http://{}/api/v1/auth/login/", test_app.base_url))
            .json(&json!({ "email": email, "password": "password123@", "remember": false }))
            .send()
            .await
            .unwrap();
        assert_eq!(login.status(), StatusCode::OK);
        let login_cookies = cookies(&login);
        assert_eq!(login_cookies.len(), 2);
        assert!(login_cookies.iter().all(|c| !c.contains("Max-Age")));

        // The refreshed pair keeps the choice.
        let refresh = login.json::<Value>().await.unwrap()["refresh"]
            .as_str()
            .unwrap()
            .to_string();
        let refreshed = client
            .post(format!(
                "http://{}/api/v1/auth/refresh-token/",
                test_app.base_url
            ))
            .json(&json!({ "refresh_token": refresh }))
            .send()
            .await
            .unwrap();
        assert_eq!(refreshed.status(), StatusCode::OK);
        let refreshed_cookies = cookies(&refreshed);
        assert_eq!(refreshed_cookies.len(), 2);
        assert!(refreshed_cookies.iter().all(|c| !c.contains("Max-Age")));
    }

    #[tokio::test]
    async fn test_login_api_invalid_credentials() {
        // Arrange
        let test_app = TestApp::spawn_app().await;
        let client = Client::new();
        let payload = json!({
            "email": "nonexistent@example.com",
            "password": "wrongpassword"
        });

        // Act
        let response = client
            .post(format!(
                "http://{}/api/v1/auth/login/",
                test_app.base_url.as_str()
            ))
            .json(&payload)
            .send()
            .await
            .unwrap();

        // Assert
        assert_eq!(response.status(), StatusCode::NOT_FOUND);
    }

    #[tokio::test]
    async fn test_login_api_empty_credentials() {
        let test_app = TestApp::spawn_app().await;
        let client = Client::new();
        let payload = json!({
            "email": "",
            "password": ""
        });

        let response = client
            .post(format!(
                "http://{}/api/v1/auth/login/",
                test_app.base_url.as_str()
            ))
            .json(&payload)
            .send()
            .await
            .unwrap();

        // Empty credentials should result in NOT_FOUND (user not found)
        assert_eq!(response.status(), StatusCode::NOT_FOUND);
    }

    #[tokio::test]
    async fn test_login_api_nonexistent_user() {
        let test_app = TestApp::spawn_app().await;
        let client = Client::new();
        let payload = json!({
            "email": "nonexistent@example.com",
            "password": "password123@"
        });

        let response = client
            .post(format!(
                "http://{}/api/v1/auth/login/",
                test_app.base_url.as_str()
            ))
            .json(&payload)
            .send()
            .await
            .unwrap();

        assert_eq!(response.status(), StatusCode::NOT_FOUND);
    }
}

mod register_tests {
    use axum::http::StatusCode;
    use reqwest::Client;
    use serde_json::json;

    use crate::setup::app::TestApp;

    #[tokio::test]
    async fn test_register_api_success() {
        // Arrange
        let test_app = TestApp::spawn_app().await;
        let client = Client::new();
        let payload = json!({
            "email": "newuser@example.com",
            "password": "password123@",
            "first_name": "John",
            "last_name": "Doe",
            "phone": "+11234567890"
        });

        // Act
        let response = client
            .post(format!(
                "http://{}/api/v1/auth/register/",
                test_app.base_url.as_str()
            ))
            .json(&payload)
            .send()
            .await
            .unwrap();

        // Assert
        assert_eq!(response.status(), StatusCode::ACCEPTED);
    }

    #[tokio::test]
    async fn test_register_api_does_not_sign_in() {
        // Arrange
        let test_app = TestApp::spawn_app().await;
        let client = Client::new();
        let payload = json!({
            "email": "cookieuser@example.com",
            "password": "password123@",
            "first_name": "Cookie",
            "last_name": "User"
        });

        // Act
        let response = client
            .post(format!(
                "http://{}/api/v1/auth/register/",
                test_app.base_url.as_str()
            ))
            .json(&payload)
            .send()
            .await
            .unwrap();

        // Assert: no session until the email link is clicked
        assert_eq!(response.status(), StatusCode::ACCEPTED);
        assert_eq!(response.headers().get_all("set-cookie").iter().count(), 0);
    }

    #[tokio::test]
    async fn test_login_api_rejects_unverified_account() {
        let test_app = TestApp::spawn_app().await;
        let client = Client::new();
        let payload = json!({ "email": "pending@example.com", "password": "password123@" });
        client
            .post(format!(
                "http://{}/api/v1/auth/register/",
                test_app.base_url
            ))
            .json(&payload)
            .send()
            .await
            .unwrap();

        let response = client
            .post(format!("http://{}/api/v1/auth/login/", test_app.base_url))
            .json(&payload)
            .send()
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::FORBIDDEN);
    }

    #[tokio::test]
    async fn test_register_api_invalid_email() {
        let test_app = TestApp::spawn_app().await;
        let client = Client::new();
        let payload = json!({
            "email": "invalid-email",
            "password": "password123@",
            "first_name": "Test",
            "last_name": "User"
        });

        let response = client
            .post(format!(
                "http://{}/api/v1/auth/register/",
                test_app.base_url.as_str()
            ))
            .json(&payload)
            .send()
            .await
            .unwrap();

        assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    }

    #[tokio::test]
    async fn test_register_api_duplicate_email() {
        let test_app = TestApp::spawn_app().await;
        let client = Client::new();

        // First registration
        let payload = json!({
            "email": "duplicate@example.com",
            "password": "password123@",
            "first_name": "Test",
            "last_name": "User"
        });

        // A confirmed account keeps its email; an unconfirmed one would be replaced.
        let response1 = crate::setup::fixture::sign_up(&test_app, &payload).await;
        assert_eq!(response1.status(), StatusCode::OK);

        // Second registration with same email
        let response2 = client
            .post(format!(
                "http://{}/api/v1/auth/register/",
                test_app.base_url.as_str()
            ))
            .json(&payload)
            .send()
            .await
            .unwrap();

        assert_eq!(response2.status(), StatusCode::CONFLICT);
    }
}

mod refresh_token_tests {
    use axum::http::StatusCode;
    use reqwest::Client;
    use serde_json::{Value, json};

    use crate::setup::app::TestApp;

    #[tokio::test]
    async fn test_refresh_token_api_success() {
        // Arrange - First register a user to get tokens
        let test_app = TestApp::spawn_app().await;
        let client = Client::new();
        let register_payload = json!({
            "email": "refreshuser@example.com",
            "password": "password123@",
            "first_name": "Refresh",
            "last_name": "User"
        });

        let register_response = crate::setup::fixture::sign_up(&test_app, &register_payload).await;

        let register_result = register_response.json::<Value>().await.unwrap();
        let refresh_token = register_result.get("refresh").unwrap().as_str().unwrap();

        // Act - Use refresh token to get new tokens
        let refresh_payload = json!({
            "refresh_token": refresh_token
        });

        let response = client
            .post(format!(
                "http://{}/api/v1/auth/refresh-token/",
                test_app.base_url.as_str()
            ))
            .json(&refresh_payload)
            .send()
            .await
            .unwrap();

        // Assert
        assert_eq!(response.status(), StatusCode::OK);

        // Check for new cookies in headers first
        let cookies: Vec<String> = response
            .headers()
            .get_all("set-cookie")
            .iter()
            .map(|h| h.to_str().unwrap().to_string())
            .collect();

        let result = response.json::<Value>().await.unwrap();
        assert!(!result.get("access").unwrap().as_str().unwrap().is_empty());
        assert!(!result.get("refresh").unwrap().as_str().unwrap().is_empty());

        // Verify new refresh token is different from old one
        let new_refresh_token = result.get("refresh").unwrap().as_str().unwrap();
        assert_ne!(refresh_token, new_refresh_token);

        assert!(cookies.len() >= 2, "Should have at least 2 cookies");
        assert!(
            cookies.iter().any(|c| c.contains("access_token=")),
            "Should have access_token cookie"
        );
        assert!(
            cookies.iter().any(|c| c.contains("refresh_token=")),
            "Should have refresh_token cookie"
        );
        assert!(cookies.iter().all(|c| c.contains("SameSite=Lax")));
    }

    #[tokio::test]
    async fn test_parallel_refreshes_with_same_token_all_succeed() {
        let test_app = TestApp::spawn_app().await;
        let client = Client::new();
        let register_payload = json!({
            "email": "paralleluser@example.com",
            "password": "password123@",
            "first_name": "Parallel",
            "last_name": "User"
        });
        let register_result = crate::setup::fixture::sign_up(&test_app, &register_payload)
            .await
            .json::<Value>()
            .await
            .unwrap();
        let refresh_token = register_result["refresh"].as_str().unwrap();

        let url = format!(
            "http://{}/api/v1/auth/refresh-token/",
            test_app.base_url.as_str()
        );
        let refresh = || {
            client
                .post(&url)
                .header("cookie", format!("refresh_token={refresh_token}"))
                .json(&json!({}))
                .send()
        };
        let (first, second) = tokio::join!(refresh(), refresh());

        assert_eq!(first.unwrap().status(), StatusCode::OK);
        assert_eq!(second.unwrap().status(), StatusCode::OK);
    }

    #[tokio::test]
    async fn test_refresh_token_api_invalid_token() {
        // Arrange
        let test_app = TestApp::spawn_app().await;
        let client = Client::new();
        let payload = json!({
            "refresh_token": "invalid_token"
        });

        // Act
        let response = client
            .post(format!(
                "http://{}/api/v1/auth/refresh-token/",
                test_app.base_url.as_str()
            ))
            .json(&payload)
            .send()
            .await
            .unwrap();

        // Assert
        assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
    }

    #[tokio::test]
    async fn test_refresh_token_api_missing_token() {
        // Arrange
        let test_app = TestApp::spawn_app().await;
        let client = Client::new();
        let payload = json!({});

        // Act
        let response = client
            .post(format!(
                "http://{}/api/v1/auth/refresh-token/",
                test_app.base_url.as_str()
            ))
            .json(&payload)
            .send()
            .await
            .unwrap();

        // Assert
        assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
    }
}

mod logout_tests {
    use axum::http::StatusCode;
    use reqwest::Client;

    use crate::setup::app::TestApp;

    #[tokio::test]
    async fn test_logout_api_success() {
        // Arrange
        let test_app = TestApp::spawn_app().await;
        let client = Client::new();

        // Act
        let response = client
            .post(format!(
                "http://{}/api/v1/auth/logout/",
                test_app.base_url.as_str()
            ))
            .send()
            .await
            .unwrap();

        // Assert
        assert_eq!(response.status(), StatusCode::NO_CONTENT);

        // Check that cookies are being cleared (should have set-cookie headers with Max-Age=0)
        let cookies: Vec<String> = response
            .headers()
            .get_all("set-cookie")
            .iter()
            .map(|h| h.to_str().unwrap().to_string())
            .collect();

        assert!(
            cookies
                .iter()
                .any(|c| c.contains("access_token=") && c.contains("Max-Age=0")),
            "Should clear access_token cookie"
        );
        assert!(
            cookies
                .iter()
                .any(|c| c.contains("refresh_token=") && c.contains("Max-Age=0")),
            "Should clear refresh_token cookie"
        );
    }
}

mod forgot_password_tests {
    use axum::http::StatusCode;
    use reqwest::Client;
    use serde_json::json;

    use crate::setup::app::TestApp;
    use axum_toasty::{core::context::Context, dto::user_dto::UserCreateDTO};

    #[tokio::test]
    async fn test_forgot_password_api_success() {
        let test_app = TestApp::spawn_app().await;

        // Create a user first
        let user_email = async {
            let context = Context::builder(test_app.begin_transaction().await).build();
            let dto = UserCreateDTO {
                email: "test@example.com".to_string(),
                password: "password123@".to_string(),
                first_name: Some("Test".to_string()),
                last_name: Some("User".to_string()),
                phone: Some("+11234567890".to_string()),
                role: None,
            };
            let user = crate::setup::fixture::create_verified_user(&context, dto)
                .await
                .unwrap()
                .data;
            let _: () = context.commit().await?;
            Ok::<std::string::String, eyre::Report>(user.email)
        }
        .await
        .unwrap();

        let client = Client::new();
        let payload = json!({
            "email": user_email
        });

        let response = client
            .post(format!(
                "http://{}/api/v1/auth/forgot-password/",
                test_app.base_url.as_str()
            ))
            .json(&payload)
            .send()
            .await
            .unwrap();

        // Will return 500 because no producer in test environment
        // but this verifies the API endpoint is working
        assert_eq!(response.status(), StatusCode::INTERNAL_SERVER_ERROR);
    }

    #[tokio::test]
    async fn test_forgot_password_api_invalid_email() {
        let test_app = TestApp::spawn_app().await;
        let client = Client::new();

        let payload = json!({
            "email": "invalid-email"
        });

        let response = client
            .post(format!(
                "http://{}/api/v1/auth/forgot-password/",
                test_app.base_url.as_str()
            ))
            .json(&payload)
            .send()
            .await
            .unwrap();

        assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    }

    #[tokio::test]
    async fn test_forgot_password_api_nonexistent_email() {
        let test_app = TestApp::spawn_app().await;
        let client = Client::new();

        let payload = json!({
            "email": "nonexistent@example.com"
        });

        let response = client
            .post(format!(
                "http://{}/api/v1/auth/forgot-password/",
                test_app.base_url.as_str()
            ))
            .json(&payload)
            .send()
            .await
            .unwrap();

        // Should return NO_CONTENT to prevent email enumeration
        assert_eq!(response.status(), StatusCode::NO_CONTENT);
    }
}

mod reset_password_tests {
    use axum::http::StatusCode;
    use reqwest::Client;
    use serde_json::{Value, json};
    use uuid::Uuid;

    use crate::setup::app::TestApp;
    use axum_toasty::{
        core::context::Context, dto::user_dto::UserCreateDTO, model::auth::password_reset_token,
        repository::auth::password_reset_repository,
    };
    use chrono::{Duration, Utc};

    // Helper function to create password reset token
    async fn create_reset_token(
        context: &Context,
        user_id: Uuid,
        otp: &str,
    ) -> password_reset_token::PasswordResetToken {
        let expires_at = Utc::now() + Duration::minutes(15);
        let reset_token = axum_toasty::model::auth::password_reset_token::PasswordResetToken {
            user_id,
            token: otp.to_string(),
            retry_count: 0,
            expires_at: expires_at.to_rfc3339(),
            id: Uuid::nil(),
            created_at: None,
            user: toasty::Deferred::default(),
        };
        password_reset_repository::create(context, reset_token)
            .await
            .unwrap()
    }

    #[tokio::test]
    async fn test_verify_reset_otp_api_counts_wrong_codes() {
        let test_app = TestApp::spawn_app().await;
        let email = async {
            let context = Context::builder(test_app.begin_transaction().await).build();
            let dto = UserCreateDTO {
                email: "otp@example.com".to_string(),
                password: "old_password123@".to_string(),
                first_name: None,
                last_name: None,
                phone: None,
                role: None,
            };
            let user = crate::setup::fixture::create_verified_user(&context, dto)
                .await
                .unwrap()
                .data;
            create_reset_token(&context, user.id, "654321").await;
            let _: () = context.commit().await?;
            Ok::<String, eyre::Report>(user.email)
        }
        .await
        .unwrap();

        let client = Client::new();
        let url = format!(
            "http://{}/api/v1/auth/verify-reset-otp/",
            test_app.base_url.as_str()
        );
        let wrong = client
            .post(&url)
            .json(&json!({ "email": email, "otp": "000000" }))
            .send()
            .await
            .unwrap();
        assert_eq!(wrong.status(), StatusCode::BAD_REQUEST);

        let right = client
            .post(&url)
            .json(&json!({ "email": email, "otp": "654321" }))
            .send()
            .await
            .unwrap();
        assert_eq!(right.status(), StatusCode::NO_CONTENT);

        let context = Context::builder(test_app.begin_transaction().await).build();
        let token = password_reset_repository::find_by_token(&context, "654321")
            .await
            .unwrap()
            .expect("code stays valid for the reset step");
        assert_eq!(token.retry_count, 1);
    }

    #[tokio::test]
    async fn test_reset_password_api_success() {
        let test_app = TestApp::spawn_app().await;

        // Create a user and OTP token
        let (user_email, otp) = async {
            let context = Context::builder(test_app.begin_transaction().await).build();
            let dto = UserCreateDTO {
                email: "test@example.com".to_string(),
                password: "old_password123@".to_string(),
                first_name: Some("Test".to_string()),
                last_name: Some("User".to_string()),
                phone: Some("+11234567890".to_string()),
                role: None,
            };
            let user = crate::setup::fixture::create_verified_user(&context, dto)
                .await
                .unwrap()
                .data;

            // Create OTP token
            let otp = "123456";
            create_reset_token(&context, user.id, otp).await;

            let _: () = context.commit().await?;

            Ok::<(std::string::String, std::string::String), eyre::Report>((
                user.email,
                otp.to_string(),
            ))
        }
        .await
        .unwrap();

        let client = Client::new();
        let payload = json!({
            "email": user_email,
            "otp": otp,
            "new_password": "new_password456"
        });

        let response = client
            .post(format!(
                "http://{}/api/v1/auth/reset-password/",
                test_app.base_url.as_str()
            ))
            .json(&payload)
            .send()
            .await
            .unwrap();

        assert_eq!(response.status(), StatusCode::NO_CONTENT);

        // Verify can login with new password
        let login_payload = json!({
            "email": user_email,
            "password": "new_password456"
        });

        let login_response = client
            .post(format!(
                "http://{}/api/v1/auth/login/",
                test_app.base_url.as_str()
            ))
            .json(&login_payload)
            .send()
            .await
            .unwrap();

        assert_eq!(login_response.status(), StatusCode::OK);
    }

    #[tokio::test]
    async fn test_reset_password_api_invalid_otp() {
        let test_app = TestApp::spawn_app().await;

        // Create a user and OTP token
        let user_email = async {
            let context = Context::builder(test_app.begin_transaction().await).build();
            let dto = UserCreateDTO {
                email: "test@example.com".to_string(),
                password: "old_password123@".to_string(),
                first_name: Some("Test".to_string()),
                last_name: Some("User".to_string()),
                phone: Some("+11234567890".to_string()),
                role: None,
            };
            let user = crate::setup::fixture::create_verified_user(&context, dto)
                .await
                .unwrap()
                .data;

            // Create OTP token
            let otp = "123456";
            create_reset_token(&context, user.id, otp).await;

            let _: () = context.commit().await?;

            Ok::<std::string::String, eyre::Report>(user.email)
        }
        .await
        .unwrap();

        let client = Client::new();
        let payload = json!({
            "email": user_email,
            "otp": "wrong_otp",
            "new_password": "new_password456"
        });

        let response = client
            .post(format!(
                "http://{}/api/v1/auth/reset-password/",
                test_app.base_url.as_str()
            ))
            .json(&payload)
            .send()
            .await
            .unwrap();

        assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    }

    #[tokio::test]
    async fn test_reset_password_api_expired_otp() {
        let test_app = TestApp::spawn_app().await;

        // Create a user and expired OTP token
        let (user_email, otp) = async {
            let context = Context::builder(test_app.begin_transaction().await).build();
            let dto = UserCreateDTO {
                email: "test@example.com".to_string(),
                password: "old_password123@".to_string(),
                first_name: Some("Test".to_string()),
                last_name: Some("User".to_string()),
                phone: Some("+11234567890".to_string()),
                role: None,
            };
            let user = crate::setup::fixture::create_verified_user(&context, dto)
                .await
                .unwrap()
                .data;

            // Create OTP token
            let otp = "123456";
            let token = create_reset_token(&context, user.id, otp).await;

            // Manually update token to be expired
            use chrono::{Duration, Utc};
            let mut active_token = token;
            active_token.expires_at = (Utc::now() - Duration::minutes(1)).to_rfc3339();
            axum_toasty::repository::auth::password_reset_repository::update(
                &context,
                active_token,
            )
            .await
            .unwrap();

            let _: () = context.commit().await?;

            Ok::<(std::string::String, std::string::String), eyre::Report>((
                user.email,
                otp.to_string(),
            ))
        }
        .await
        .unwrap();

        let client = Client::new();
        let payload = json!({
            "email": user_email,
            "otp": otp,
            "new_password": "new_password456"
        });

        let response = client
            .post(format!(
                "http://{}/api/v1/auth/reset-password/",
                test_app.base_url.as_str()
            ))
            .json(&payload)
            .send()
            .await
            .unwrap();

        assert_eq!(response.status(), StatusCode::BAD_REQUEST);

        let result = response.json::<Value>().await.unwrap();
        assert!(
            result
                .get("message")
                .unwrap()
                .as_str()
                .unwrap()
                .contains("expired")
        );
    }

    #[tokio::test]
    async fn test_reset_password_api_invalid_email() {
        let test_app = TestApp::spawn_app().await;
        let client = Client::new();

        let payload = json!({
            "email": "invalid-email",
            "otp": "123456",
            "new_password": "new_password456"
        });

        let response = client
            .post(format!(
                "http://{}/api/v1/auth/reset-password/",
                test_app.base_url.as_str()
            ))
            .json(&payload)
            .send()
            .await
            .unwrap();

        assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    }

    #[tokio::test]
    async fn test_reset_password_api_empty_password() {
        let test_app = TestApp::spawn_app().await;

        // Create a user and OTP token
        let (user_email, otp) = async {
            let context = Context::builder(test_app.begin_transaction().await).build();
            let dto = UserCreateDTO {
                email: "test@example.com".to_string(),
                password: "old_password123@".to_string(),
                first_name: Some("Test".to_string()),
                last_name: Some("User".to_string()),
                phone: Some("+11234567890".to_string()),
                role: None,
            };
            let user = crate::setup::fixture::create_verified_user(&context, dto)
                .await
                .unwrap()
                .data;

            // Create OTP token
            let otp = "123456";
            create_reset_token(&context, user.id, otp).await;

            let _: () = context.commit().await?;

            Ok::<(std::string::String, std::string::String), eyre::Report>((
                user.email,
                otp.to_string(),
            ))
        }
        .await
        .unwrap();

        let client = Client::new();
        let payload = json!({
            "email": user_email,
            "otp": otp,
            "new_password": ""
        });

        let response = client
            .post(format!(
                "http://{}/api/v1/auth/reset-password/",
                test_app.base_url.as_str()
            ))
            .json(&payload)
            .send()
            .await
            .unwrap();

        assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    }
}

mod google_login_tests {
    use axum_toasty::config::setting::Setting;
    use reqwest::{Client, StatusCode, redirect::Policy};

    use crate::setup::app::TestApp;

    fn client() -> Client {
        Client::builder().redirect(Policy::none()).build().unwrap()
    }

    #[tokio::test]
    async fn test_google_login_redirects_by_config() {
        let test_app = TestApp::spawn_app().await;
        let response = client()
            .get(format!("http://{}/api/v1/auth/google/", test_app.base_url))
            .send()
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::SEE_OTHER);
        let location = response.headers()["location"].to_str().unwrap();
        // The local .env may or may not hold Google credentials.
        if Setting::new().google_client_id.is_some() {
            assert!(location.starts_with("https://accounts.google.com/"));
        } else {
            assert_eq!(location, "/auth/login?error=google_unavailable");
        }
    }

    fn query_value(url: &str, name: &str) -> String {
        let query = url
            .split_once('?')
            .map(|(_, query)| query)
            .unwrap_or_default();
        form_urlencoded::parse(query.as_bytes())
            .find(|(key, _)| key == name)
            .map(|(_, value)| value.into_owned())
            .unwrap()
    }

    /// Starts a Google sign-in and returns the state Google would send back.
    async fn start(test_app: &TestApp) -> String {
        let response = client()
            .get(format!("http://{}/api/v1/auth/google/", test_app.base_url))
            .send()
            .await
            .unwrap();
        let location = response.headers()["location"].to_str().unwrap();
        query_value(location, "state")
    }

    #[tokio::test]
    async fn test_google_callback_signs_in_and_links_the_account() {
        let test_app = TestApp::spawn_app().await;
        for _ in 0..2 {
            let state = start(&test_app).await;
            let response = client()
                .get(format!(
                    "http://{}/api/v1/auth/google/callback/?code=code&state={state}",
                    test_app.base_url
                ))
                .header("cookie", format!("google_oauth_state={state}"))
                .send()
                .await
                .unwrap();
            assert_eq!(response.status(), StatusCode::OK);
            let cookies: Vec<_> = response
                .headers()
                .get_all("set-cookie")
                .iter()
                .map(|value| value.to_str().unwrap().to_string())
                .collect();
            assert!(
                cookies
                    .iter()
                    .any(|cookie| cookie.starts_with("access_token="))
            );
        }
    }

    async fn callback_page(test_app: &TestApp, redirect_cookie: &str) -> String {
        let state = start(test_app).await;
        client()
            .get(format!(
                "http://{}/api/v1/auth/google/callback/?code=code&state={state}",
                test_app.base_url
            ))
            .header(
                "cookie",
                format!("google_oauth_state={state}; google_oauth_redirect={redirect_cookie}"),
            )
            .send()
            .await
            .unwrap()
            .text()
            .await
            .unwrap()
    }

    #[tokio::test]
    async fn test_google_callback_returns_to_the_requested_page() {
        let test_app = TestApp::spawn_app().await;
        let page = callback_page(&test_app, "/admin/users?q=a").await;
        assert!(page.contains(r#"location.replace("/admin/users?q=a")"#));

        for unsafe_path in [
            "//evil.com",
            "https://evil.com",
            "/\\evil.com",
            "/\"</script>",
        ] {
            let page = callback_page(&test_app, unsafe_path).await;
            assert!(page.contains(r#"location.replace("/")"#), "{unsafe_path}");
        }
    }

    #[tokio::test]
    async fn test_google_login_keeps_a_safe_redirect() {
        let test_app = TestApp::spawn_app().await;
        let response = client()
            .get(format!(
                "http://{}/api/v1/auth/google/?redirect_to=%2Fadmin",
                test_app.base_url
            ))
            .send()
            .await
            .unwrap();
        let cookies: Vec<_> = response
            .headers()
            .get_all("set-cookie")
            .iter()
            .map(|value| value.to_str().unwrap().to_string())
            .collect();
        if Setting::new().google_client_id.is_some() {
            assert!(
                cookies
                    .iter()
                    .any(|c| c.starts_with("google_oauth_redirect=/admin;"))
            );
        } else {
            assert_eq!(
                response.headers()["location"],
                "/auth/login?error=google_unavailable&redirectTo=%2Fadmin"
            );
        }
    }

    #[tokio::test]
    async fn test_google_callback_rejects_wrong_state() {
        let test_app = TestApp::spawn_app().await;
        let response = client()
            .get(format!(
                "http://{}/api/v1/auth/google/callback/?code=x&state=forged",
                test_app.base_url
            ))
            .header("cookie", "google_oauth_state=real")
            .send()
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::SEE_OTHER);
        assert_eq!(
            response.headers()["location"],
            "/auth/login?error=google_failed"
        );
    }
}

mod session_security_tests {
    use axum::http::StatusCode;
    use chrono::{Duration, Utc};
    use reqwest::Client;
    use serde_json::{Value, json};

    use crate::setup::app::TestApp;
    use axum_toasty::{
        core::context::Context,
        model::auth::password_reset_token::PasswordResetToken,
        repository::{auth::password_reset_repository, user_repository},
    };

    /// Registers a user and returns its (access, refresh) tokens.
    async fn register(test_app: &TestApp, email: &str) -> (String, String) {
        let body = crate::setup::fixture::sign_up(
            test_app,
            &json!({ "email": email, "password": "password123@" }),
        )
        .await
        .json::<Value>()
        .await
        .unwrap();
        (
            body["access"].as_str().unwrap().to_string(),
            body["refresh"].as_str().unwrap().to_string(),
        )
    }

    async fn refresh_status(test_app: &TestApp, refresh: &str) -> reqwest::StatusCode {
        Client::new()
            .post(format!(
                "http://{}/api/v1/auth/refresh-token/",
                test_app.base_url
            ))
            .json(&json!({ "refresh_token": refresh }))
            .send()
            .await
            .unwrap()
            .status()
    }

    #[tokio::test]
    async fn test_refresh_token_is_not_an_access_token() {
        let test_app = TestApp::spawn_app().await;
        let (_, refresh) = register(&test_app, "typ@example.com").await;

        let response = Client::new()
            .get(format!("http://{}/api/v1/user/profile/", test_app.base_url))
            .bearer_auth(&refresh)
            .send()
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
    }

    #[tokio::test]
    async fn test_change_password_signs_out_other_sessions() {
        let test_app = TestApp::spawn_app().await;
        let (access, old_refresh) = register(&test_app, "change@example.com").await;

        let response = Client::new()
            .post(format!(
                "http://{}/api/v1/auth/change-password/",
                test_app.base_url
            ))
            .bearer_auth(&access)
            .json(&json!({ "old_password": "password123@", "new_password": "password456@" }))
            .send()
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::NO_CONTENT);
        assert_eq!(response.headers().get_all("set-cookie").iter().count(), 2);
        assert_eq!(
            refresh_status(&test_app, &old_refresh).await,
            StatusCode::UNAUTHORIZED
        );
    }

    #[tokio::test]
    async fn test_reset_password_signs_out_every_session() {
        let test_app = TestApp::spawn_app().await;
        let (_, old_refresh) = register(&test_app, "reset@example.com").await;
        async {
            let context = Context::builder(test_app.begin_transaction().await).build();
            let user = user_repository::find_by_email(&context, "reset@example.com")
                .await?
                .unwrap();
            password_reset_repository::create(
                &context,
                PasswordResetToken {
                    user_id: user.id,
                    token: "123456".to_string(),
                    expires_at: (Utc::now() + Duration::minutes(15)).to_rfc3339(),
                    ..Default::default()
                },
            )
            .await?;
            let _: () = context.commit().await?;
            Ok::<(), eyre::Report>(())
        }
        .await
        .unwrap();

        let response = Client::new()
            .post(format!(
                "http://{}/api/v1/auth/reset-password/",
                test_app.base_url
            ))
            .json(&json!({
                "email": "reset@example.com",
                "otp": "123456",
                "new_password": "password456@"
            }))
            .send()
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::NO_CONTENT);
        assert_eq!(
            refresh_status(&test_app, &old_refresh).await,
            StatusCode::UNAUTHORIZED
        );
    }
}

mod verify_code_tests {
    use axum::http::StatusCode;
    use axum_toasty::{
        core::context::Context,
        repository::{auth::email_verify_code_repository, user_repository},
    };
    use reqwest::Client;
    use serde_json::{Value, json};
    use uuid::Uuid;

    use crate::setup::app::TestApp;

    async fn register(test_app: &TestApp, email: &str) -> Uuid {
        let response = Client::new()
            .post(format!(
                "http://{}/api/v1/auth/register/",
                test_app.base_url
            ))
            .json(&json!({ "email": email, "password": "password123@" }))
            .send()
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::ACCEPTED);
        let context = Context::builder(test_app.begin_transaction().await).build();
        user_repository::find_by_email(&context, email)
            .await
            .unwrap()
            .unwrap()
            .id
    }

    async fn stored_code(test_app: &TestApp, user_id: Uuid) -> Option<(String, i32)> {
        let context = Context::builder(test_app.begin_transaction().await).build();
        email_verify_code_repository::find_by_user_id(&context, user_id)
            .await
            .unwrap()
            .map(|c| (c.code, c.retry_count))
    }

    async fn submit(test_app: &TestApp, email: &str, code: &str) -> reqwest::Response {
        Client::new()
            .post(format!(
                "http://{}/api/v1/auth/verify-email-code/",
                test_app.base_url
            ))
            .json(&json!({ "email": email, "code": code }))
            .send()
            .await
            .unwrap()
    }

    #[tokio::test]
    async fn test_verify_email_code_signs_in() {
        let test_app = TestApp::spawn_app().await;
        let user_id = register(&test_app, "code@example.com").await;
        let (code, _) = stored_code(&test_app, user_id).await.unwrap();

        let response = submit(&test_app, "code@example.com", &code).await;

        assert_eq!(response.status(), StatusCode::OK);
        assert!(response.headers().get_all("set-cookie").iter().count() > 0);
        assert_eq!(response.json::<Value>().await.unwrap()["signed_in"], true);
        assert!(stored_code(&test_app, user_id).await.is_none());
    }

    #[tokio::test]
    async fn test_verify_email_code_counts_wrong_attempts() {
        let test_app = TestApp::spawn_app().await;
        let user_id = register(&test_app, "wrong@example.com").await;
        let (code, _) = stored_code(&test_app, user_id).await.unwrap();
        let wrong = if code == "000000" { "111111" } else { "000000" };

        let response = submit(&test_app, "wrong@example.com", wrong).await;

        assert_eq!(response.status(), StatusCode::BAD_REQUEST);
        assert_eq!(stored_code(&test_app, user_id).await.unwrap().1, 1);
    }

    #[tokio::test]
    async fn test_unverified_login_keeps_new_code() {
        let test_app = TestApp::spawn_app().await;
        let user_id = register(&test_app, "again@example.com").await;

        let response = Client::new()
            .post(format!("http://{}/api/v1/auth/login/", test_app.base_url))
            .json(&json!({ "email": "again@example.com", "password": "password123@" }))
            .send()
            .await
            .unwrap();

        assert_eq!(response.status(), StatusCode::FORBIDDEN);
        let (code, _) = stored_code(&test_app, user_id).await.unwrap();
        let response = submit(&test_app, "again@example.com", &code).await;
        assert_eq!(response.status(), StatusCode::OK);
    }

    #[tokio::test]
    async fn test_resend_verification_hides_unknown_email() {
        let test_app = TestApp::spawn_app().await;

        let response = Client::new()
            .post(format!(
                "http://{}/api/v1/auth/resend-verification/",
                test_app.base_url
            ))
            .json(&json!({ "email": "nobody@example.com" }))
            .send()
            .await
            .unwrap();

        assert_eq!(response.status(), StatusCode::NO_CONTENT);
    }
}
