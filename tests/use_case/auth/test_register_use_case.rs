#[cfg(test)]
mod register_use_case_tests {
    use crate::setup::app::TestApp;
    use axum::http::HeaderMap;
    use axum_toasty::{
        core::context::Context,
        dto::{auth_dto::RegisterDTO, user_dto::UserCreateDTO},
        repository::user_repository,
        use_case::{auth::register_use_case, user::create_user_use_case},
    };

    #[tokio::test]
    async fn test_register_success_full_fields() {
        let test_app = TestApp::spawn_app().await;
        let context = Context::builder(test_app.begin_transaction().await).build();

        let dto = RegisterDTO {
            email: "newuser@example.com".to_string(),
            password: "password123@".to_string(),
            first_name: Some("John".to_string()),
            last_name: Some("Doe".to_string()),
            phone: Some("+11234567890".to_string()),
        };

        let headers = HeaderMap::new();

        let result = register_use_case::execute(&context, dto, headers).await;
        assert!(result.is_ok());

        let response = result.unwrap();
        assert_eq!(response.status.as_u16(), 202);
        // No session before the email is confirmed.
        assert!(response.headers.is_none());
    }

    #[tokio::test]
    async fn test_register_duplicate_email() {
        let test_app = TestApp::spawn_app().await;
        let context = Context::builder(test_app.begin_transaction().await).build();

        // Create a user first
        let create_dto = UserCreateDTO {
            role: None,
            email: "existing@example.com".to_string(),
            password: "password123@".to_string(),
            first_name: Some("Existing".to_string()),
            last_name: Some("User".to_string()),
            phone: Some("+11234567890".to_string()),
        };
        let user = create_user_use_case::execute(&context, create_dto)
            .await
            .unwrap()
            .data;
        let mut user = user_repository::find_by_id(&context, user.id)
            .await
            .unwrap()
            .unwrap();
        user.email_verified_at = Some("2026-01-01T00:00:00Z".to_string());
        user_repository::update(&context, user).await.unwrap();

        // Try to register with the same email
        let dto = RegisterDTO {
            email: "existing@example.com".to_string(),
            password: "password123@".to_string(),
            first_name: Some("New".to_string()),
            last_name: Some("User".to_string()),
            phone: Some("+19876543210".to_string()),
        };

        let headers = HeaderMap::new();

        let result = register_use_case::execute(&context, dto, headers).await;
        assert!(result.is_err());

        let error = result.unwrap_err();
        assert_eq!(error.status.as_u16(), 409);
        assert_eq!(error.message, "Email address already exists");
    }

    #[tokio::test]
    async fn test_register_replaces_unverified_account() {
        let test_app = TestApp::spawn_app().await;
        let context = Context::builder(test_app.begin_transaction().await).build();
        let dto = |phone: &str| RegisterDTO {
            email: "squat@example.com".to_string(),
            password: "password123@".to_string(),
            first_name: None,
            last_name: None,
            phone: Some(phone.to_string()),
        };

        register_use_case::execute(&context, dto("+11234567890"), HeaderMap::new())
            .await
            .unwrap();
        register_use_case::execute(&context, dto("+19876543210"), HeaderMap::new())
            .await
            .unwrap();

        let user = user_repository::find_by_email(&context, "squat@example.com")
            .await
            .unwrap()
            .unwrap();
        assert_eq!(user.phone.as_deref(), Some("+19876543210"));
    }

    #[tokio::test]
    async fn test_register_invalid_email_format() {
        let test_app = TestApp::spawn_app().await;
        let context = Context::builder(test_app.begin_transaction().await).build();

        let dto = RegisterDTO {
            email: "invalid-email".to_string(),
            password: "password123@".to_string(),
            first_name: Some("Test".to_string()),
            last_name: Some("User".to_string()),
            phone: Some("+11234567890".to_string()),
        };

        let headers = HeaderMap::new();

        let result = register_use_case::execute(&context, dto, headers).await;
        assert!(result.is_err());
    }

    #[tokio::test]
    async fn test_register_queues_verification_email() {
        use async_trait::async_trait;
        use axum_toasty::core::r#async::messaging::MessageProducer;
        use std::sync::{Arc, Mutex};

        #[derive(Default)]
        struct RecordingProducer(Arc<Mutex<Vec<String>>>);

        #[async_trait]
        impl MessageProducer for RecordingProducer {
            async fn publish_event_json(&self, json: &str, _: Option<&str>) -> eyre::Result<()> {
                self.0.lock().unwrap().push(json.to_string());
                Ok(())
            }
        }

        let test_app = TestApp::spawn_app().await;
        let sent = Arc::new(Mutex::new(Vec::new()));
        let producer: Arc<Box<dyn MessageProducer>> =
            Arc::new(Box::new(RecordingProducer(sent.clone())));
        let context = Context::builder(test_app.begin_transaction().await)
            .producer(producer)
            .build();
        let dto = RegisterDTO {
            email: "fresh@example.com".to_string(),
            password: "password123@".to_string(),
            first_name: None,
            last_name: None,
            phone: None,
        };

        register_use_case::execute(&context, dto, HeaderMap::new())
            .await
            .unwrap();

        let sent = sent.lock().unwrap();
        assert!(
            sent.iter()
                .any(|event| event.contains("/auth/verify-email?email=")
                    && event.contains("fresh@example.com"))
        );
    }
}
