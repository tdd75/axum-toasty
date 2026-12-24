mod create_user_tests {
    use axum_toasty::core::context::Context;
    use reqwest::Client;
    use serde_json::{Value, json};
    use uuid::Uuid;

    use crate::setup::{app::TestApp, fixture::login_admin_user};

    #[tokio::test]
    async fn test_create_user() {
        // Arrange
        let test_app = TestApp::spawn_app().await;
        let client = Client::new();

        let access_token = async {
            let mut context = Context::builder(test_app.begin_transaction().await).build();
            let (access_token, _) = login_admin_user(&mut context).await;
            let _: () = context.commit().await?;
            Ok::<std::string::String, eyre::Report>(access_token)
        }
        .await
        .unwrap();

        let payload = json!({
            "email": "john.doe@example.com".to_string(),
            "password": "password",
            "first_name": "John".to_string(),
            "last_name": "Doe".to_string(),
        });

        // Act
        let response = client
            .post(format!(
                "http://{}/api/v1/user/",
                test_app.base_url.as_str()
            ))
            .json(&payload)
            .bearer_auth(access_token)
            .send()
            .await
            .unwrap();

        // Assert
        let status = response.status();
        if !status.is_success() {
            let error_body = response.text().await.unwrap();
            panic!(
                "Request failed with status: {}, body: {}",
                status, error_body
            );
        }
        let result = &response.json::<Value>().await.unwrap();

        assert!(
            result
                .get("id")
                .unwrap()
                .as_str()
                .unwrap()
                .parse::<Uuid>()
                .is_ok()
        );
        assert_eq!(
            result.get("email").unwrap().as_str().unwrap(),
            payload.get("email").unwrap().as_str().unwrap(),
        );
        assert!(result.get("password").is_none());
        assert_eq!(
            result.get("first_name").unwrap().as_str().unwrap(),
            payload.get("first_name").unwrap().as_str().unwrap(),
        );
        assert_eq!(
            result.get("last_name").unwrap().as_str().unwrap(),
            payload.get("last_name").unwrap().as_str().unwrap(),
        );
    }
}

mod get_user_tests {
    use axum_toasty::core::context::Context;
    use axum_toasty::use_case::user::create_user_use_case;
    use reqwest::{Client, StatusCode};
    use serde_json::Value;
    use uuid::Uuid;

    use crate::{setup::app::TestApp, setup::fixture::login_admin_user};
    use axum_toasty::dto::user_dto::UserCreateDTO;

    #[tokio::test]
    async fn test_get_user_success() {
        // Arrange
        let test_app = TestApp::spawn_app().await;
        let client = Client::new();

        let (access_token, user) = async {
            let mut context = Context::builder(test_app.begin_transaction().await).build();
            let (access_token, _) = login_admin_user(&mut context).await;
            let dto = UserCreateDTO {
                email: "get.user@example.com".to_string(),
                password: "password123@".to_string(),
                first_name: Some("Test".to_string()),
                last_name: Some("User".to_string()),
                phone: Some("+11234567890".to_string()),
                role: None,
            };
            let user = create_user_use_case::execute(&context, dto)
                .await
                .unwrap()
                .data;
            let _: () = context.commit().await?;
            Ok::<(std::string::String, axum_toasty::dto::user_dto::UserDTO), eyre::Report>((
                access_token,
                user,
            ))
        }
        .await
        .unwrap();

        // Act
        let response = client
            .get(format!(
                "http://{}/api/v1/user/{}/",
                test_app.base_url.as_str(),
                user.id
            ))
            .bearer_auth(access_token)
            .send()
            .await
            .unwrap();

        // Assert
        assert_eq!(response.status(), StatusCode::OK);
        let result = &response.json::<Value>().await.unwrap();
        assert_eq!(
            result.get("id").unwrap().as_str().unwrap(),
            user.id.to_string()
        );
        assert_eq!(result.get("email").unwrap().as_str().unwrap(), user.email);
    }

    #[tokio::test]
    async fn test_get_user_not_found() {
        // Arrange
        let test_app = TestApp::spawn_app().await;
        let client = Client::new();
        let non_existent_id = Uuid::from_u128(9999);

        let access_token = async {
            let mut context = Context::builder(test_app.begin_transaction().await).build();
            let (access_token, _) = login_admin_user(&mut context).await;
            let _: () = context.commit().await?;
            Ok::<std::string::String, eyre::Report>(access_token)
        }
        .await
        .unwrap();

        // Act
        let response = client
            .get(format!(
                "http://{}/api/v1/user/{}/",
                test_app.base_url.as_str(),
                non_existent_id
            ))
            .bearer_auth(access_token)
            .send()
            .await
            .unwrap();

        // Assert
        assert_eq!(response.status(), StatusCode::NOT_FOUND);
    }
}

mod delete_user_tests {
    use reqwest::{Client, StatusCode};
    use uuid::Uuid;

    use crate::setup::{app::TestApp, fixture::login_admin_user};
    use axum_toasty::{
        core::context::Context, dto::user_dto::UserCreateDTO, repository::user_repository,
        use_case::user::create_user_use_case,
    };

    #[tokio::test]
    async fn test_delete_user_success() {
        // Arrange
        let test_app = TestApp::spawn_app().await;
        let client = Client::new();

        let (access_token, user_id) = async {
            let mut context = Context::builder(test_app.begin_transaction().await).build();
            let (access_token, _) = login_admin_user(&mut context).await;
            let dto = UserCreateDTO {
                email: "delete.me@example.com".to_string(),
                password: "password123@".to_string(),
                first_name: Some("Test".to_string()),
                last_name: Some("User".to_string()),
                phone: Some("+11234567890".to_string()),
                role: None,
            };
            let user_to_delete = create_user_use_case::execute(&context, dto)
                .await
                .unwrap()
                .data;
            let _: () = context.commit().await?;
            Ok::<(std::string::String, Uuid), eyre::Report>((access_token, user_to_delete.id))
        }
        .await
        .unwrap();

        // Act
        let response = client
            .delete(format!(
                "http://{}/api/v1/user/{}/",
                test_app.base_url.as_str(),
                user_id
            ))
            .bearer_auth(access_token)
            .send()
            .await
            .unwrap();

        // Assert
        assert_eq!(response.status(), StatusCode::NO_CONTENT);
        let new_txn =
            axum_toasty::core::context::Context::builder(test_app.begin_transaction().await)
                .build();
        let new_context = new_txn;
        let deleted_user = user_repository::find_by_id(&new_context, user_id)
            .await
            .unwrap();
        assert!(deleted_user.is_none());
    }
}

mod update_user_tests {
    use reqwest::{Client, StatusCode};
    use serde_json::{Value, json};
    use uuid::Uuid;

    use crate::setup::{app::TestApp, fixture::login_admin_user};
    use axum_toasty::{
        core::context::Context, dto::user_dto::UserCreateDTO, use_case::user::create_user_use_case,
    };

    #[tokio::test]
    async fn test_update_user_success() {
        // Arrange
        let test_app = TestApp::spawn_app().await;
        let client = Client::new();

        let (access_token, user_id) = async {
            let mut context = Context::builder(test_app.begin_transaction().await).build();
            let (access_token, _) = login_admin_user(&mut context).await;
            let dto = UserCreateDTO {
                email: "update.me@example.com".to_string(),
                password: "password123@".to_string(),
                first_name: Some("Test".to_string()),
                last_name: Some("User".to_string()),
                phone: Some("+11234567890".to_string()),
                role: None,
            };
            let user_to_update = create_user_use_case::execute(&context, dto)
                .await
                .unwrap()
                .data;
            let _: () = context.commit().await?;
            Ok::<(std::string::String, Uuid), eyre::Report>((access_token, user_to_update.id))
        }
        .await
        .unwrap();

        let payload = json!({
            "first_name": "Updated",
            "last_name": "Name"
        });

        // Act
        let response = client
            .patch(format!(
                "http://{}/api/v1/user/{}/",
                test_app.base_url.as_str(),
                user_id
            ))
            .json(&payload)
            .bearer_auth(access_token)
            .send()
            .await
            .unwrap();

        // Assert
        assert_eq!(response.status(), StatusCode::OK);
        let result = &response.json::<Value>().await.unwrap();
        assert_eq!(
            result.get("first_name").unwrap().as_str().unwrap(),
            "Updated"
        );
        assert_eq!(result.get("last_name").unwrap().as_str().unwrap(), "Name");
    }

    #[tokio::test]
    async fn test_update_user_not_found() {
        // Arrange
        let test_app = TestApp::spawn_app().await;
        let client = Client::new();
        let non_existent_id = Uuid::from_u128(9999);

        let access_token = async {
            let mut context = Context::builder(test_app.begin_transaction().await).build();
            let (access_token, _) = login_admin_user(&mut context).await;
            let _: () = context.commit().await?;
            Ok::<std::string::String, eyre::Report>(access_token)
        }
        .await
        .unwrap();

        let payload = json!({
            "first_name": "Updated"
        });

        // Act
        let response = client
            .patch(format!(
                "http://{}/api/v1/user/{}/",
                test_app.base_url.as_str(),
                non_existent_id
            ))
            .json(&payload)
            .bearer_auth(access_token)
            .send()
            .await
            .unwrap();

        // Assert
        assert_eq!(response.status(), StatusCode::NOT_FOUND);
    }
}

mod search_user_tests {
    use axum_toasty::{
        core::context::Context, dto::user_dto::UserCreateDTO, use_case::user::create_user_use_case,
    };
    use reqwest::{Client, StatusCode};
    use serde_json::Value;
    use uuid::Uuid;

    use crate::setup::{
        app::TestApp,
        fixture::{login_admin_user, login_normal_user},
    };

    #[tokio::test]
    async fn test_search_user_by_email() {
        // Arrange
        let test_app = TestApp::spawn_app().await;
        let client = Client::new();

        let (access_token, user1_id) = async {
            let mut context = Context::builder(test_app.begin_transaction().await).build();
            let (access_token, _) = login_admin_user(&mut context).await;
            let dto1 = UserCreateDTO {
                email: "search1@example.com".to_string(),
                password: "password123@".to_string(),
                first_name: Some("Test".to_string()),
                last_name: Some("User".to_string()),
                phone: Some("+11234567890".to_string()),
                role: None,
            };
            let user1 = create_user_use_case::execute(&context, dto1)
                .await
                .unwrap()
                .data;
            let dto2 = UserCreateDTO {
                email: "search2@example.com".to_string(),
                password: "password123@".to_string(),
                first_name: Some("Test".to_string()),
                last_name: Some("User".to_string()),
                phone: Some("+11234567890".to_string()),
                role: None,
            };
            let _ = create_user_use_case::execute(&context, dto2)
                .await
                .unwrap()
                .data;
            let _: () = context.commit().await?;
            Ok::<(std::string::String, Uuid), eyre::Report>((access_token, user1.id))
        }
        .await
        .unwrap();

        // Act
        let response = client
            .get(format!(
                "http://{}/api/v1/user/?email=search1@example.com",
                test_app.base_url.as_str()
            ))
            .bearer_auth(access_token)
            .send()
            .await
            .unwrap();

        // Assert
        assert_eq!(response.status(), StatusCode::OK);
        let result: Value = response.json().await.unwrap();
        let items = result.get("items").unwrap().as_array().unwrap();
        assert_eq!(items.len(), 1);
        assert_eq!(
            items[0].get("id").unwrap().as_str().unwrap(),
            user1_id.to_string()
        );
    }

    #[tokio::test]
    async fn test_search_user_no_filters() {
        // Arrange
        let test_app = TestApp::spawn_app().await;
        let client = Client::new();

        let access_token = async {
            let mut context = Context::builder(test_app.begin_transaction().await).build();
            let (access_token, _user) = login_admin_user(&mut context).await;
            let dto3 = UserCreateDTO {
                email: "search3@example.com".to_string(),
                password: "password123@".to_string(),
                first_name: Some("Test".to_string()),
                last_name: Some("User".to_string()),
                phone: Some("+11234567890".to_string()),
                role: None,
            };
            let _ = create_user_use_case::execute(&context, dto3)
                .await
                .unwrap()
                .data;
            let dto4 = UserCreateDTO {
                email: "search4@example.com".to_string(),
                password: "password123@".to_string(),
                first_name: Some("Test".to_string()),
                last_name: Some("User".to_string()),
                phone: Some("+11234567890".to_string()),
                role: None,
            };
            let _ = create_user_use_case::execute(&context, dto4)
                .await
                .unwrap()
                .data;
            let _: () = context.commit().await?;
            Ok::<std::string::String, eyre::Report>(access_token)
        }
        .await
        .unwrap();

        // Act
        let response = client
            .get(format!(
                "http://{}/api/v1/user/",
                test_app.base_url.as_str()
            ))
            .bearer_auth(access_token)
            .send()
            .await
            .unwrap();

        // Assert
        assert_eq!(response.status(), StatusCode::OK);
        let result: Value = response.json().await.unwrap();
        let items = result.get("items").unwrap().as_array().unwrap();
        // Includes the logged-in user + 2 created users
        assert_eq!(items.len(), 3);
        assert_eq!(result.get("count").unwrap().as_u64().unwrap(), 3);
    }

    #[tokio::test]
    async fn test_search_user_with_order_by() {
        // Arrange
        let test_app = TestApp::spawn_app().await;
        let client = reqwest::Client::new();

        let access_token = async {
            let mut context = Context::builder(test_app.begin_transaction().await).build();
            let (access_token, _) = login_admin_user(&mut context).await;

            let test_users = vec![
                UserCreateDTO {
                    email: "order_alice@example.com".to_string(),
                    password: "password123@".to_string(),
                    first_name: Some("Alice".to_string()),
                    last_name: Some("Smith".to_string()),
                    phone: None,
                    role: None,
                },
                UserCreateDTO {
                    email: "order_bob@example.com".to_string(),
                    password: "password123@".to_string(),
                    first_name: Some("Bob".to_string()),
                    last_name: Some("Johnson".to_string()),
                    phone: None,
                    role: None,
                },
                UserCreateDTO {
                    email: "order_charlie@example.com".to_string(),
                    password: "password123@".to_string(),
                    first_name: Some("Charlie".to_string()),
                    last_name: Some("Brown".to_string()),
                    phone: None,
                    role: None,
                },
            ];

            for user_dto in test_users {
                create_user_use_case::execute(&context, user_dto)
                    .await
                    .unwrap();
            }
            let _: () = context.commit().await?;
            Ok::<std::string::String, eyre::Report>(access_token)
        }
        .await
        .unwrap();

        // Act - Test ordering by first_name ascending
        let response_asc = client
            .get(format!(
                "http://{}/api/v1/user/?email=order_&order_by=+first_name",
                test_app.base_url.as_str()
            ))
            .bearer_auth(&access_token)
            .send()
            .await
            .unwrap();

        let response_desc = client
            .get(format!(
                "http://{}/api/v1/user/?email=order_&order_by=-first_name",
                test_app.base_url.as_str()
            ))
            .bearer_auth(&access_token)
            .send()
            .await
            .unwrap();

        // Assert
        assert_eq!(response_asc.status(), StatusCode::OK);
        let result_asc: Value = response_asc.json().await.unwrap();
        let items_asc = result_asc.get("items").unwrap().as_array().unwrap();
        assert_eq!(items_asc.len(), 3);

        let first_names_asc: Vec<&str> = items_asc
            .iter()
            .map(|item| item.get("first_name").unwrap().as_str().unwrap())
            .collect();
        assert_eq!(first_names_asc, vec!["Alice", "Bob", "Charlie"]);

        assert_eq!(response_desc.status(), StatusCode::OK);
        let result_desc: Value = response_desc.json().await.unwrap();
        let items_desc = result_desc.get("items").unwrap().as_array().unwrap();
        assert_eq!(items_desc.len(), 3);

        let first_names_desc: Vec<&str> = items_desc
            .iter()
            .map(|item| item.get("first_name").unwrap().as_str().unwrap())
            .collect();
        assert_eq!(first_names_desc, vec!["Charlie", "Bob", "Alice"]);
    }

    #[tokio::test]
    async fn test_search_user_applies_configured_page_size_limit() {
        let test_app = TestApp::spawn_app_with_page_size_limit(2).await;
        let client = reqwest::Client::new();

        let access_token = async {
            let mut context = Context::builder(test_app.begin_transaction().await).build();
            let (access_token, _) = login_admin_user(&mut context).await;

            for i in 1..=5 {
                let dto = UserCreateDTO {
                    email: format!("page_limit_{}@example.com", i),
                    password: "password123@".to_string(),
                    first_name: Some(format!("Limit{}", i)),
                    last_name: Some("User".to_string()),
                    phone: None,
                    role: None,
                };
                create_user_use_case::execute(&context, dto).await.unwrap();
            }

            let _: () = context.commit().await?;
            Ok::<std::string::String, eyre::Report>(access_token)
        }
        .await
        .unwrap();

        let response = client
            .get(format!(
                "http://{}/api/v1/user/?email=page_limit_&page_size=10&order_by=+id",
                test_app.base_url.as_str()
            ))
            .bearer_auth(access_token)
            .send()
            .await
            .unwrap();

        assert_eq!(response.status(), StatusCode::OK);
        let result: Value = response.json().await.unwrap();
        let items = result.get("items").unwrap().as_array().unwrap();
        assert_eq!(items.len(), 2);
        assert_eq!(result.get("count").unwrap().as_u64().unwrap(), 5);
    }

    #[tokio::test]
    async fn test_search_user_applies_configured_page_size_limit_without_query() {
        let test_app = TestApp::spawn_app_with_page_size_limit(2).await;
        let client = reqwest::Client::new();

        let access_token = async {
            let mut context = Context::builder(test_app.begin_transaction().await).build();
            let (access_token, _) = login_admin_user(&mut context).await;

            for i in 1..=5 {
                let dto = UserCreateDTO {
                    email: format!("page_limit_no_query_{}@example.com", i),
                    password: "password123@".to_string(),
                    first_name: Some(format!("NoQueryLimit{}", i)),
                    last_name: Some("User".to_string()),
                    phone: None,
                    role: None,
                };
                create_user_use_case::execute(&context, dto).await.unwrap();
            }

            let _: () = context.commit().await?;
            Ok::<std::string::String, eyre::Report>(access_token)
        }
        .await
        .unwrap();

        let response = client
            .get(format!(
                "http://{}/api/v1/user/",
                test_app.base_url.as_str()
            ))
            .bearer_auth(access_token)
            .send()
            .await
            .unwrap();

        assert_eq!(response.status(), StatusCode::OK);
        let result: Value = response.json().await.unwrap();
        let items = result.get("items").unwrap().as_array().unwrap();
        assert_eq!(items.len(), 2);
        assert_eq!(result.get("count").unwrap().as_u64().unwrap(), 6);
    }

    #[tokio::test]
    async fn test_search_user_forbidden_for_normal_user() {
        // Arrange
        let test_app = TestApp::spawn_app().await;
        let client = reqwest::Client::new();

        let access_token = async {
            let mut context = Context::builder(test_app.begin_transaction().await).build();
            let (access_token, _) = login_normal_user(&mut context).await;
            let _: () = context.commit().await?;
            Ok::<std::string::String, eyre::Report>(access_token)
        }
        .await
        .unwrap();

        // Act
        let response = client
            .get(format!(
                "http://{}/api/v1/user/",
                test_app.base_url.as_str()
            ))
            .bearer_auth(access_token)
            .send()
            .await
            .unwrap();

        // Assert
        assert_eq!(response.status(), StatusCode::FORBIDDEN);
    }
}

mod profile_avatar_tests {
    use axum_toasty::core::context::Context;
    use reqwest::{Client, StatusCode};
    use serde_json::{Value, json};
    use uuid::Uuid;

    use crate::setup::{app::TestApp, fixture::login_normal_user};

    async fn login(test_app: &TestApp) -> String {
        let mut context = Context::builder(test_app.begin_transaction().await).build();
        let (access_token, _) = login_normal_user(&mut context).await;
        context.commit().await.unwrap();
        access_token
    }

    // Presigns and writes the file as the client would; returns the upload id.
    async fn upload_avatar(test_app: &TestApp, token: &str) -> Uuid {
        let storage = test_app.storage.clone().unwrap();
        let presigned: Value = Client::new()
            .post(format!(
                "http://{}/api/v1/upload/presign/",
                test_app.base_url
            ))
            .bearer_auth(token)
            .json(&json!({"kind": "avatar", "content_type": "image/png", "size": 10}))
            .send()
            .await
            .unwrap()
            .json()
            .await
            .unwrap();
        let key = storage
            .key_of(presigned["upload_url"].as_str().unwrap())
            .unwrap();
        storage
            .operator()
            .write_with(&key, b"fake-image".to_vec())
            .content_type("image/png")
            .await
            .unwrap();
        presigned["upload_id"]
            .as_str()
            .unwrap()
            .parse::<Uuid>()
            .unwrap()
    }

    async fn patch_profile(test_app: &TestApp, token: &str, body: Value) -> reqwest::Response {
        Client::new()
            .patch(format!("http://{}/api/v1/user/profile/", test_app.base_url))
            .bearer_auth(token)
            .json(&body)
            .send()
            .await
            .unwrap()
    }

    async fn set_avatar(test_app: &TestApp, token: &str, upload_id: Uuid) -> String {
        let response = patch_profile(test_app, token, json!({"avatar_upload_id": upload_id})).await;
        assert_eq!(response.status(), StatusCode::OK);
        let body: Value = response.json().await.unwrap();
        body["avatar"].as_str().unwrap().to_string()
    }

    #[tokio::test]
    async fn test_update_profile_replaces_and_removes_avatar() {
        let test_app = TestApp::spawn_app().await;
        let storage = test_app.storage.clone().unwrap();
        let token = login(&test_app).await;

        let first_id = upload_avatar(&test_app, &token).await;
        let first_key = storage
            .key_of(&set_avatar(&test_app, &token, first_id).await)
            .unwrap();
        assert!(first_key.starts_with("avatar/") && first_key.ends_with(".png"));

        let second_id = upload_avatar(&test_app, &token).await;
        let second_key = storage
            .key_of(&set_avatar(&test_app, &token, second_id).await)
            .unwrap();
        assert!(!storage.operator().exists(&first_key).await.unwrap());

        let response = patch_profile(&test_app, &token, json!({"avatar_upload_id": null})).await;
        let body: Value = response.json().await.unwrap();
        assert!(body["avatar"].is_null());
        assert!(!storage.operator().exists(&second_key).await.unwrap());
    }

    #[tokio::test]
    async fn test_update_profile_rejects_used_upload() {
        let test_app = TestApp::spawn_app().await;
        let token = login(&test_app).await;

        let upload_id = upload_avatar(&test_app, &token).await;
        set_avatar(&test_app, &token, upload_id).await;
        let response =
            patch_profile(&test_app, &token, json!({"avatar_upload_id": upload_id})).await;

        assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    }
}

mod admin_management_tests {
    use axum_toasty::{
        core::context::Context,
        model::upload::Upload,
        repository::{upload_repository, user_repository},
    };
    use reqwest::{Client, StatusCode};
    use serde_json::{Value, json};
    use uuid::Uuid;

    use crate::setup::{app::TestApp, fixture::login_admin_user};

    async fn setup() -> (TestApp, String, Uuid) {
        let test_app = TestApp::spawn_app().await;
        let mut context = Context::builder(test_app.begin_transaction().await).build();
        let (token, _) = login_admin_user(&mut context).await;
        let admin_id = context.user.as_ref().unwrap().id;
        context.commit().await.unwrap();
        (test_app, token, admin_id)
    }

    fn url(test_app: &TestApp, path: &str) -> String {
        format!("http://{}/api/v1/user/{path}", test_app.base_url)
    }

    #[tokio::test]
    async fn test_create_user_with_role_and_phone() {
        let (test_app, token, _) = setup().await;
        let client = Client::new();

        let created: Value = client
            .post(url(&test_app, ""))
            .bearer_auth(&token)
            .json(&json!({"email": "mod@example.com", "password": "password", "phone": "+84912345678", "role": "admin"}))
            .send()
            .await
            .unwrap()
            .json()
            .await
            .unwrap();
        assert_eq!(created["role"], "admin");
        assert_eq!(created["phone"], "+84912345678");

        let list: Value = client
            .get(url(&test_app, "?role=admin&email=mod@"))
            .bearer_auth(&token)
            .send()
            .await
            .unwrap()
            .json()
            .await
            .unwrap();
        assert_eq!(list["count"], 1);

        let response = client
            .post(url(&test_app, ""))
            .bearer_auth(&token)
            .json(
                &json!({"email": "bad@example.com", "password": "password", "phone": "0912345678"}),
            )
            .send()
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    }

    #[tokio::test]
    async fn test_admin_cannot_delete_or_demote_self() {
        let (test_app, token, admin_id) = setup().await;
        let client = Client::new();

        let response = client
            .delete(url(&test_app, &format!("{admin_id}/")))
            .bearer_auth(&token)
            .send()
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::BAD_REQUEST);

        let response = client
            .put(url(&test_app, &format!("{admin_id}/role/")))
            .bearer_auth(&token)
            .json(&json!({"role": "user"}))
            .send()
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::BAD_REQUEST);

        let response = client
            .put(url(&test_app, &format!("{admin_id}/status/")))
            .bearer_auth(&token)
            .json(&json!({"active": false}))
            .send()
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    }

    /// Signs up a member and returns their id and token pair.
    async fn member(test_app: &TestApp, email: &str) -> (Uuid, String, String) {
        let tokens: Value = crate::setup::fixture::sign_up(
            test_app,
            &json!({"email": email, "password": "password123@", "first_name": "Mem"}),
        )
        .await
        .json()
        .await
        .unwrap();
        let profile: Value = Client::new()
            .get(format!("http://{}/api/v1/user/profile/", test_app.base_url))
            .bearer_auth(tokens["access"].as_str().unwrap())
            .send()
            .await
            .unwrap()
            .json()
            .await
            .unwrap();
        (
            profile["id"].as_str().unwrap().parse::<Uuid>().unwrap(),
            tokens["access"].as_str().unwrap().to_string(),
            tokens["refresh"].as_str().unwrap().to_string(),
        )
    }

    async fn login_status(test_app: &TestApp, email: &str, password: &str) -> StatusCode {
        Client::new()
            .post(format!("http://{}/api/v1/auth/login/", test_app.base_url))
            .json(&json!({"email": email, "password": password}))
            .send()
            .await
            .unwrap()
            .status()
    }

    async fn refresh_status(test_app: &TestApp, refresh: &str) -> StatusCode {
        Client::new()
            .post(format!(
                "http://{}/api/v1/auth/refresh-token/",
                test_app.base_url
            ))
            .json(&json!({"refresh_token": refresh}))
            .send()
            .await
            .unwrap()
            .status()
    }

    #[tokio::test]
    async fn test_locked_account_cannot_sign_in_until_unlocked() {
        let (test_app, token, _) = setup().await;
        let client = Client::new();
        let (id, access, refresh) = member(&test_app, "locked@example.com").await;

        let locked: Value = client
            .put(url(&test_app, &format!("{id}/status/")))
            .bearer_auth(&token)
            .json(&json!({"active": false}))
            .send()
            .await
            .unwrap()
            .json()
            .await
            .unwrap();
        assert_eq!(locked["active"], false);
        assert_eq!(locked["security"]["session_count"], 0);

        let profile = client
            .get(format!("http://{}/api/v1/user/profile/", test_app.base_url))
            .bearer_auth(&access)
            .send()
            .await
            .unwrap();
        assert_eq!(profile.status(), StatusCode::UNAUTHORIZED);
        assert_eq!(
            refresh_status(&test_app, &refresh).await,
            StatusCode::UNAUTHORIZED
        );
        assert_eq!(
            login_status(&test_app, "locked@example.com", "password123@").await,
            StatusCode::FORBIDDEN
        );

        client
            .put(url(&test_app, &format!("{id}/status/")))
            .bearer_auth(&token)
            .json(&json!({"active": true}))
            .send()
            .await
            .unwrap();
        assert_eq!(
            login_status(&test_app, "locked@example.com", "password123@").await,
            StatusCode::OK
        );
    }

    #[tokio::test]
    async fn test_admin_sets_password_and_revokes_sessions() {
        let (test_app, token, _) = setup().await;
        let client = Client::new();
        let (id, _, refresh) = member(&test_app, "pw@example.com").await;

        let weak = client
            .put(url(&test_app, &format!("{id}/password/")))
            .bearer_auth(&token)
            .json(&json!({"password": "123"}))
            .send()
            .await
            .unwrap();
        assert_eq!(weak.status(), StatusCode::BAD_REQUEST);

        let response = client
            .put(url(&test_app, &format!("{id}/password/")))
            .bearer_auth(&token)
            .json(&json!({"password": "NewP@ssw0rd1"}))
            .send()
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::OK);
        assert_eq!(
            refresh_status(&test_app, &refresh).await,
            StatusCode::UNAUTHORIZED
        );
        assert_eq!(
            login_status(&test_app, "pw@example.com", "NewP@ssw0rd1").await,
            StatusCode::OK
        );

        let response = client
            .delete(url(&test_app, &format!("{id}/sessions/")))
            .bearer_auth(&token)
            .send()
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::NO_CONTENT);
        let detail: Value = client
            .get(url(&test_app, &format!("{id}/")))
            .bearer_auth(&token)
            .send()
            .await
            .unwrap()
            .json()
            .await
            .unwrap();
        assert_eq!(detail["security"]["session_count"], 0);
        assert_eq!(detail["has_password"], true);
    }

    #[tokio::test]
    async fn test_admin_changes_role_verification_and_quota() {
        let (test_app, token, _) = setup().await;
        let client = Client::new();
        let (id, access, _) = member(&test_app, "quota@example.com").await;
        let put = |path: &str, body: Value| {
            client
                .put(url(&test_app, &format!("{id}/{path}/")))
                .bearer_auth(&token)
                .json(&body)
                .send()
        };

        let user: Value = put("role", json!({"role": "admin"}))
            .await
            .unwrap()
            .json()
            .await
            .unwrap();
        assert_eq!(user["role"], "admin");

        let user: Value = put("email-verification", json!({"verified": false}))
            .await
            .unwrap()
            .json()
            .await
            .unwrap();
        assert_eq!(user["email_verified"], false);
        put("email-verification", json!({"verified": true}))
            .await
            .unwrap();

        let user: Value = put("quota", json!({"quota_bytes": 1024}))
            .await
            .unwrap()
            .json()
            .await
            .unwrap();
        assert_eq!(user["storage_quota_bytes"], 1024);
        assert_eq!(user["storage"]["quota_bytes"], 1024);
        let presign = client
            .post(format!("http://{}/api/v1/upload/presign/", test_app.base_url))
            .bearer_auth(&access)
            .json(&json!({"kind": "file", "content_type": "text/plain", "size": 2048, "file_name": "a.txt"}))
            .send()
            .await
            .unwrap();
        assert_eq!(presign.status(), StatusCode::BAD_REQUEST);

        let user: Value = put("quota", json!({"quota_bytes": null}))
            .await
            .unwrap()
            .json()
            .await
            .unwrap();
        assert!(user["storage_quota_bytes"].is_null());
        assert_eq!(user["storage"]["quota_bytes"], 2_u64 * 1024 * 1024 * 1024);
    }

    #[tokio::test]
    async fn test_delete_user_removes_their_files() {
        let (test_app, token, _) = setup().await;
        let storage = test_app.storage.clone().unwrap();
        let created: Value = Client::new()
            .post(url(&test_app, ""))
            .bearer_auth(&token)
            .json(&json!({"email": "gone@example.com", "password": "password"}))
            .send()
            .await
            .unwrap()
            .json()
            .await
            .unwrap();
        let user_id = created["id"].as_str().unwrap().parse::<Uuid>().unwrap();

        let context = Context::builder(test_app.begin_transaction().await).build();
        upload_repository::create(
            &context,
            Upload {
                user_id,
                kind: "file".to_string(),
                object_key: "file/gone.txt".to_string(),
                content_type: "text/plain".to_string(),
                size: 5,
                status: "attached".to_string(),
                ..Default::default()
            },
        )
        .await
        .unwrap();
        context.commit().await.unwrap();
        storage
            .write("file/gone.txt", b"hello".to_vec(), "text/plain")
            .await
            .unwrap();

        let response = Client::new()
            .delete(url(&test_app, &format!("{user_id}/")))
            .bearer_auth(&token)
            .send()
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::NO_CONTENT);

        let context = Context::builder(test_app.begin_transaction().await).build();
        assert!(
            upload_repository::find_by_user(&context, user_id)
                .await
                .unwrap()
                .is_empty()
        );
        assert!(
            user_repository::find_by_id(&context, user_id)
                .await
                .unwrap()
                .is_none()
        );
        assert!(storage.stat("file/gone.txt").await.unwrap().is_none());
    }

    #[tokio::test]
    async fn test_user_list_shows_storage_usage() {
        let (test_app, token, _) = setup().await;
        let client = Client::new();
        let created: Value = client
            .post(url(&test_app, ""))
            .bearer_auth(&token)
            .json(&json!({"email": "busy@example.com", "password": "password"}))
            .send()
            .await
            .unwrap()
            .json()
            .await
            .unwrap();
        let user_id = created["id"].as_str().unwrap().parse::<Uuid>().unwrap();

        let context = Context::builder(test_app.begin_transaction().await).build();
        for (key, size, status, share) in [
            ("file/a.txt", 5, "attached", Some("tok".to_string())),
            ("file/b.txt", 3, "pending", None),
        ] {
            upload_repository::create(
                &context,
                Upload {
                    user_id,
                    kind: "file".to_string(),
                    object_key: key.to_string(),
                    content_type: "text/plain".to_string(),
                    size,
                    status: status.to_string(),
                    share_token: share,
                    ..Default::default()
                },
            )
            .await
            .unwrap();
        }
        context.commit().await.unwrap();

        let list: Value = client
            .get(url(&test_app, "?email=busy@"))
            .bearer_auth(&token)
            .send()
            .await
            .unwrap()
            .json()
            .await
            .unwrap();
        let storage = &list["items"][0]["storage"];
        assert_eq!(storage["file_count"], 1);
        assert_eq!(storage["used_bytes"], 8);
        assert_eq!(storage["shared_count"], 1);
    }
}

mod delete_account_tests {
    use axum_toasty::core::context::Context;
    use reqwest::{Client, StatusCode};
    use serde_json::json;

    use crate::setup::{app::TestApp, fixture::login_normal_user};

    #[tokio::test]
    async fn test_delete_own_account_needs_password() {
        let test_app = TestApp::spawn_app().await;
        let client = Client::new();
        let mut context = Context::builder(test_app.begin_transaction().await).build();
        let (token, _) = login_normal_user(&mut context).await;
        context.commit().await.unwrap();
        let url = format!("http://{}/api/v1/user/profile/", test_app.base_url);

        let wrong = client
            .delete(&url)
            .bearer_auth(&token)
            .json(&json!({ "confirmation": "nope" }))
            .send()
            .await
            .unwrap();
        assert_eq!(wrong.status(), StatusCode::BAD_REQUEST);

        let deleted = client
            .delete(&url)
            .bearer_auth(&token)
            .json(&json!({ "confirmation": "user_password" }))
            .send()
            .await
            .unwrap();
        assert_eq!(deleted.status(), StatusCode::NO_CONTENT);
        assert!(
            deleted
                .headers()
                .get_all("set-cookie")
                .iter()
                .any(|cookie| cookie.to_str().unwrap().starts_with("refresh_token=;"))
        );

        let after = client.get(&url).bearer_auth(&token).send().await.unwrap();
        assert_eq!(after.status(), StatusCode::UNAUTHORIZED);
    }
}
