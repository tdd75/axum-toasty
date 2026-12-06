#[cfg(test)]
mod sync_user_data_use_case_tests {
    use crate::setup::app::TestApp;
    use axum::http::StatusCode;
    use axum_toasty::use_case::user::sync_user_data_use_case;

    fn create_test_user() -> axum_toasty::model::user::User {
        axum_toasty::model::user::User {
            email_verified_at: None,
            google_linked_at: None,
            disabled_at: None,
            storage_quota_bytes: None,
            avatar: None,
            id: 1,
            email: "test@example.com".to_string(),
            password: "hashedpassword".to_string(),
            role: "User".to_string(),
            first_name: Some("Test".to_string()),
            last_name: Some("User".to_string()),
            display_name: None,
            phone: None,
            created_at: Some(chrono::Utc::now().to_rfc3339()),
            updated_at: Some(chrono::Utc::now().to_rfc3339()),
            created_user_id: None,
            updated_user_id: None,

            password_reset_tokens: toasty::Deferred::default(),
            refresh_tokens: toasty::Deferred::default(),
        }
    }

    #[tokio::test]
    async fn test_fetch_user_data_rejects_other_users() {
        let test_app = TestApp::spawn_app().await;
        let app_state = test_app.create_app_state();
        let test_user = create_test_user();

        let result = sync_user_data_use_case::fetch_user_data(
            app_state,
            test_user,
            "999999".to_string().into(),
            "en".to_string(),
        )
        .await;

        assert_eq!(result.unwrap_err().status, StatusCode::FORBIDDEN);
    }

    #[tokio::test]
    async fn test_fetch_user_data_boundary_values() {
        let test_app = TestApp::spawn_app().await;
        let app_state = test_app.create_app_state();

        let test_cases = vec![
            ("1", false),           // Valid format
            ("100", false),         // Valid format
            ("-1", false),          // Valid format but likely not found
            ("0", false),           // Valid format
            ("", true),             // Invalid - empty
            ("abc", true),          // Invalid - letters
            ("12.5", true),         // Invalid - decimal
            ("999999999999", true), // Invalid - overflow
        ];

        for (input, should_be_bad_request) in test_cases {
            let test_user = create_test_user();
            let result = sync_user_data_use_case::fetch_user_data(
                app_state.clone(),
                test_user,
                input.to_string().into(),
                "en".to_string(),
            )
            .await;

            assert!(result.is_err());
            let error = result.unwrap_err();

            if should_be_bad_request {
                assert_eq!(
                    error.status,
                    StatusCode::BAD_REQUEST,
                    "Input '{}' should return BAD_REQUEST",
                    input
                );
            }
        }
    }

    #[tokio::test]
    async fn test_fetch_user_data_success_with_existing_user() {
        use axum_toasty::core::context::Context;
        use axum_toasty::dto::user_dto::UserCreateDTO;
        use axum_toasty::use_case::user::create_user_use_case;

        let test_app = TestApp::spawn_app().await;

        // Create a real user inside a committed transaction
        let user_id = async {
            let context = Context::builder(test_app.begin_transaction().await).build();
            let user_dto = UserCreateDTO {
                role: None,
                email: "sync_success@example.com".to_string(),
                password: "password123@".to_string(),
                first_name: Some("Sync".to_string()),
                last_name: Some("Test".to_string()),
                phone: None,
            };
            let created = create_user_use_case::execute(&context, user_dto).await?;
            let _: () = context.commit().await?;
            Ok::<_, eyre::Report>(created.data.id)
        }
        .await
        .unwrap();

        let app_state = test_app.create_app_state();
        let test_user = create_test_user();

        let result = sync_user_data_use_case::fetch_user_data(
            app_state,
            test_user,
            user_id.to_string().into(),
            "en".to_string(),
        )
        .await;

        assert!(result.is_ok());
        let response = result.unwrap();
        assert_eq!(response.status, StatusCode::OK);
        assert_eq!(response.data.email, "sync_success@example.com");
        assert_eq!(response.data.first_name, Some("Sync".to_string()));
    }
}
