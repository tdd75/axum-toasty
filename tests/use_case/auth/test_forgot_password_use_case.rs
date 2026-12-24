#[cfg(test)]
mod forgot_password_use_case_tests {
    use crate::setup::app::TestApp;
    use async_trait::async_trait;
    use axum::http::HeaderMap;
    use axum_toasty::{
        core::r#async::messaging::MessageProducer,
        core::context::Context,
        dto::{auth_dto::ForgotPasswordDTO, user_dto::UserCreateDTO},
        model::auth::password_reset_token,
        repository::auth::password_reset_repository,
        use_case::auth::forgot_password_use_case,
    };
    use chrono::{Duration, Utc};
    use std::sync::Arc;
    use uuid::Uuid;

    struct MockProducer;

    #[async_trait]
    impl MessageProducer for MockProducer {
        async fn publish_event_json(
            &self,
            _event_json: &str,
            _destination: Option<&str>,
        ) -> eyre::Result<()> {
            Ok::<_, eyre::Report>(())
        }
    }

    struct FailingProducer;

    #[async_trait]
    impl MessageProducer for FailingProducer {
        async fn publish_event_json(
            &self,
            _event_json: &str,
            _destination: Option<&str>,
        ) -> eyre::Result<()> {
            Err(eyre::eyre!("Publish failed"))
        }
    }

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
    async fn test_forgot_password_nonexistent_email() {
        let test_app = TestApp::spawn_app().await;
        let context = Context::builder(test_app.begin_transaction().await).build();

        // Request password reset for non-existent email
        let dto = ForgotPasswordDTO {
            email: "nonexistent@example.com".to_string(),
        };

        let result = forgot_password_use_case::execute(&context, dto, &HeaderMap::new()).await;

        // Should still return success to prevent email enumeration
        assert!(result.is_ok());
        let response = result.unwrap();
        assert_eq!(response.status.as_u16(), 204);
    }

    #[tokio::test]
    async fn test_forgot_password_invalid_email_format() {
        let test_app = TestApp::spawn_app().await;
        let context = Context::builder(test_app.begin_transaction().await).build();

        // Request password reset with invalid email format
        let dto = ForgotPasswordDTO {
            email: "invalid-email".to_string(),
        };

        let result = forgot_password_use_case::execute(&context, dto, &HeaderMap::new()).await;

        assert!(result.is_err());
        let error = result.unwrap_err();
        assert_eq!(error.status.as_u16(), 400);
        assert!(error.message.contains("email"));
    }

    #[tokio::test]
    async fn test_forgot_password_replaces_existing_token() {
        let test_app = TestApp::spawn_app().await;
        let context = Context::builder(test_app.begin_transaction().await).build();

        // Create test user
        let user_dto = UserCreateDTO {
            role: None,
            email: "test@example.com".to_string(),
            password: "password123@".to_string(),
            first_name: Some("Test".to_string()),
            last_name: Some("User".to_string()),
            phone: Some("+11234567890".to_string()),
        };
        let created_user = crate::setup::fixture::create_verified_user(&context, user_dto)
            .await
            .unwrap()
            .data;

        // Manually create first OTP token
        let otp1 = "111111";
        create_reset_token(&context, created_user.id, otp1).await;

        // Second password reset request (should replace first token)
        let dto2 = ForgotPasswordDTO {
            email: "test@example.com".to_string(),
        };
        let result2 = forgot_password_use_case::execute(&context, dto2, &HeaderMap::new()).await;
        // Will fail due to no producer, but token should be replaced
        assert!(result2.is_err());

        // Verify first token was deleted and new one was created
        let token1 = password_reset_repository::find_by_token(&context, otp1)
            .await
            .unwrap();
        assert!(token1.is_none());

        // Clean up - new token exists
        password_reset_repository::delete_by_user_id(&context, created_user.id)
            .await
            .unwrap();
    }

    #[tokio::test]
    async fn test_forgot_password_empty_email() {
        let test_app = TestApp::spawn_app().await;
        let context = Context::builder(test_app.begin_transaction().await).build();

        // Request password reset with empty email
        let dto = ForgotPasswordDTO {
            email: "".to_string(),
        };

        let result = forgot_password_use_case::execute(&context, dto, &HeaderMap::new()).await;

        assert!(result.is_err());
        let error = result.unwrap_err();
        assert_eq!(error.status.as_u16(), 400);
    }

    #[tokio::test]
    async fn test_forgot_password_multiple_requests_deletes_old_token() {
        let test_app = TestApp::spawn_app().await;
        let context = Context::builder(test_app.begin_transaction().await).build();

        // Create test user
        let user_dto = UserCreateDTO {
            role: None,
            email: "multi@example.com".to_string(),
            password: "password123@".to_string(),
            first_name: Some("Test".to_string()),
            last_name: None,
            phone: None,
        };
        let created_user = crate::setup::fixture::create_verified_user(&context, user_dto)
            .await
            .unwrap()
            .data;

        // Create an old token manually
        let old_otp = "111111";
        let old_token = axum_toasty::model::auth::password_reset_token::PasswordResetToken {
            user_id: created_user.id,
            token: old_otp.to_string(),
            retry_count: 0,
            expires_at: ((Utc::now() + Duration::minutes(15)).to_rfc3339()),
            id: Uuid::nil(),
            created_at: None,
            user: toasty::Deferred::default(),
        };
        password_reset_repository::create(&context, old_token)
            .await
            .unwrap();

        // Request password reset (should delete old token)
        let dto = ForgotPasswordDTO {
            email: "multi@example.com".to_string(),
        };

        let _result = forgot_password_use_case::execute(&context, dto, &HeaderMap::new()).await;

        // Verify old token was deleted
        let old_token_result = password_reset_repository::find_by_token(&context, old_otp).await;
        assert!(old_token_result.is_ok());
        assert!(old_token_result.unwrap().is_none());

        // Clean up
        password_reset_repository::delete_by_user_id(&context, created_user.id)
            .await
            .unwrap();
    }

    #[tokio::test]
    async fn test_forgot_password_success_with_producer() {
        let test_app = TestApp::spawn_app().await;
        let producer: Arc<Box<dyn MessageProducer>> = Arc::new(Box::new(MockProducer));
        let context = Context::builder(test_app.begin_transaction().await)
            .producer(producer)
            .build();

        // Create test user
        let user_dto = UserCreateDTO {
            role: None,
            email: "producer_test@example.com".to_string(),
            password: "password123@".to_string(),
            first_name: Some("Test".to_string()),
            last_name: Some("User".to_string()),
            phone: None,
        };
        crate::setup::fixture::create_verified_user(&context, user_dto)
            .await
            .unwrap();

        // Request password reset
        let dto = ForgotPasswordDTO {
            email: "producer_test@example.com".to_string(),
        };

        let result = forgot_password_use_case::execute(&context, dto, &HeaderMap::new()).await;

        // Should succeed with mock producer
        assert!(result.is_ok());
        assert_eq!(result.unwrap().status.as_u16(), 204);
    }

    #[tokio::test]
    async fn test_forgot_password_success_user_without_first_name() {
        let test_app = TestApp::spawn_app().await;
        let producer: Arc<Box<dyn MessageProducer>> = Arc::new(Box::new(MockProducer));
        let context = Context::builder(test_app.begin_transaction().await)
            .producer(producer)
            .build();

        // Create user without first_name
        let user_dto = UserCreateDTO {
            role: None,
            email: "no_name_producer@example.com".to_string(),
            password: "password123@".to_string(),
            first_name: None,
            last_name: None,
            phone: None,
        };
        crate::setup::fixture::create_verified_user(&context, user_dto)
            .await
            .unwrap();

        let dto = ForgotPasswordDTO {
            email: "no_name_producer@example.com".to_string(),
        };

        let result = forgot_password_use_case::execute(&context, dto, &HeaderMap::new()).await;

        assert!(result.is_ok());
        assert_eq!(result.unwrap().status.as_u16(), 204);
    }

    #[tokio::test]
    async fn test_forgot_password_failing_producer() {
        let test_app = TestApp::spawn_app().await;
        let producer: Arc<Box<dyn MessageProducer>> = Arc::new(Box::new(FailingProducer));
        let context = Context::builder(test_app.begin_transaction().await)
            .producer(producer)
            .build();

        // Create test user
        let user_dto = UserCreateDTO {
            role: None,
            email: "fail_producer@example.com".to_string(),
            password: "password123@".to_string(),
            first_name: Some("Fail".to_string()),
            last_name: Some("Test".to_string()),
            phone: None,
        };
        crate::setup::fixture::create_verified_user(&context, user_dto)
            .await
            .unwrap();

        let dto = ForgotPasswordDTO {
            email: "fail_producer@example.com".to_string(),
        };

        let result = forgot_password_use_case::execute(&context, dto, &HeaderMap::new()).await;

        // Should fail because producer fails to publish
        assert!(result.is_err());
        let error = result.unwrap_err();
        assert_eq!(error.status.as_u16(), 500);
    }

    #[tokio::test]
    async fn test_forgot_password_sends_code_to_account_without_password() {
        let test_app = TestApp::spawn_app().await;
        let producer: Arc<Box<dyn MessageProducer>> = Arc::new(Box::new(MockProducer));
        let context = Context::builder(test_app.begin_transaction().await)
            .producer(producer)
            .build();
        let seeded = axum_toasty::repository::user_repository::create(
            &context,
            axum_toasty::model::user::User {
                email: "owner@example.com".to_string(),
                role: "admin".to_string(),
                ..Default::default()
            },
        )
        .await
        .unwrap();

        let dto = ForgotPasswordDTO {
            email: "owner@example.com".to_string(),
        };
        forgot_password_use_case::execute(&context, dto, &HeaderMap::new())
            .await
            .unwrap();

        let token = password_reset_repository::find_by_user_id(&context, seeded.id)
            .await
            .unwrap();
        assert!(token.is_some());
    }
}
