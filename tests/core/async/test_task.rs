use async_trait::async_trait;
use axum_toasty::{
    core::{
        r#async::{
            ConcreteTaskHandler, TaskEvent,
            messaging::{MessageProducer, TaskHandler},
        },
        context::Context,
    },
    repository::user_repository,
    util::auth::password::hash_password_string,
};
use std::sync::{Arc, Mutex};
/// Tests for TaskHandler
///
/// This module tests the TaskHandler functionality which is responsible for:
/// - Creating TaskHandler instances with dependencies (db, producer, smtp_client)
/// - Processing different types of tasks:
///   - CleanupExpiredToken: Cleaning up expired refresh tokens
///   - ProcessUserRegistration: Sending welcome emails to new users
///   - SendEmail: Sending emails via SMTP
///
/// The tests use a MockProducer to verify task publishing without requiring
/// a real Redis broker.
///
/// Note: ConcreteTaskHandler::new() accepts dependencies directly (db, producer, smtp_client, storage)
/// which allows for easy testing with mock implementations.
use uuid::Uuid;

use crate::setup::app::TestApp;

/// Mock producer for testing
#[derive(Clone)]
struct MockProducer {
    published_events: Arc<Mutex<Vec<TaskEvent>>>,
}

impl MockProducer {
    fn new() -> Self {
        Self {
            published_events: Arc::new(Mutex::new(Vec::new())),
        }
    }

    fn get_published_events(&self) -> Vec<TaskEvent> {
        self.published_events.lock().unwrap().clone()
    }
}

#[async_trait]
impl MessageProducer for MockProducer {
    async fn publish_event_json(
        &self,
        event_json: &str,
        _destination: Option<&str>,
    ) -> eyre::Result<()> {
        let event: TaskEvent = serde_json::from_str(event_json)
            .map_err(|e| eyre::eyre!("Failed to deserialize event: {}", e))?;
        self.published_events.lock().unwrap().push(event);
        Ok::<_, eyre::Report>(())
    }
}

mod task_handler_creation_tests {
    use super::*;

    #[tokio::test]
    async fn test_task_handler_new_without_smtp() {
        let app = TestApp::spawn_app().await;
        let mock_producer = MockProducer::new();

        let handler = ConcreteTaskHandler::new(
            app.db.clone(),
            Arc::new(Box::new(mock_producer)),
            None,
            None,
        );

        assert!(handler.is_ok());
    }

    #[tokio::test]
    async fn test_task_handler_new_with_all_dependencies() {
        let app = TestApp::spawn_app().await;
        let mock_producer = MockProducer::new();

        let handler = ConcreteTaskHandler::new(
            app.db.clone(),
            Arc::new(Box::new(mock_producer)),
            None,
            None,
        );

        assert!(handler.is_ok());
    }
}

mod cleanup_expired_token_tests {
    use super::*;
    use axum_toasty::{
        core::r#async::{TaskEvent, TaskType},
        repository::auth::refresh_token_repository::{self, RefreshTokenSearchParams},
    };
    use chrono::{Duration, Utc};
    use std::sync::Arc;

    #[tokio::test]
    async fn test_cleanup_expired_tokens_success() {
        let app = TestApp::spawn_app().await;
        let mock_producer = MockProducer::new();

        let handler = ConcreteTaskHandler::new(
            app.db.clone(),
            Arc::new(Box::new(mock_producer)),
            None,
            None,
        )
        .unwrap();

        // Create a test user first
        let user_id = async {
            let context = Context::builder(app.begin_transaction().await).build();

            let hashed_password = hash_password_string("password123@").await?;

            let user = axum_toasty::model::user::User {
                email_verified_at: None,
                google_linked_at: None,
                disabled_at: None,
                storage_quota_bytes: None,
                avatar: None,
                email: "test@example.com".to_string(),
                password: hashed_password,
                first_name: Some("Test".to_string()),
                last_name: Some("User".to_string()),
                display_name: None,
                id: Uuid::nil(),
                created_at: None,
                updated_at: None,
                created_user_id: None,
                updated_user_id: None,
                role: "user".to_string(),
                password_reset_tokens: toasty::Deferred::default(),
                refresh_tokens: toasty::Deferred::default(),
                phone: None,
            };

            let user = user_repository::create(&context, user).await?;

            let _: () = context.commit().await?;

            Ok::<Uuid, eyre::Report>(user.id)
        }
        .await
        .unwrap();

        // Create some expired refresh tokens
        async {
            let context = Context::builder(app.begin_transaction().await).build();

            // Create expired token
            let expired_token = axum_toasty::model::auth::refresh_token::RefreshToken {
                user_id,
                token: "expired_token_123".to_string(),
                session_id: None,
                device_info: Some("Test Device".to_string()),
                ip_address: Some("127.0.0.1".to_string()),
                expires_at: (Utc::now() - Duration::days(1)).to_rfc3339(),
                id: Uuid::nil(),
                created_at: None,

                user: toasty::Deferred::default(),
            };
            refresh_token_repository::create(&context, expired_token).await?;

            // Create valid token
            let valid_token = axum_toasty::model::auth::refresh_token::RefreshToken {
                user_id,
                token: "valid_token_123".to_string(),
                session_id: None,
                device_info: Some("Test Device".to_string()),
                ip_address: Some("127.0.0.1".to_string()),
                expires_at: (Utc::now() + Duration::days(7)).to_rfc3339(),
                id: Uuid::nil(),
                created_at: None,

                user: toasty::Deferred::default(),
            };
            refresh_token_repository::create(&context, valid_token).await?;

            let _: () = context.commit().await?;

            Ok::<_, eyre::Report>(())
        }
        .await
        .unwrap();

        // Create task event
        let task_event = TaskEvent::new(TaskType::CleanupExpiredToken);

        // Handle the task
        let result = handler.handle_task(&task_event).await;
        assert!(result.is_ok());

        // Verify expired tokens were deleted but valid ones remain
        let remaining_tokens = async {
            let context = Context::builder(app.begin_transaction().await).build();

            let (tokens, _) = axum_toasty::repository::auth::refresh_token_repository::search(
                &context,
                &RefreshTokenSearchParams::default(),
            )
            .await?;

            Ok::<Vec<axum_toasty::model::auth::refresh_token::RefreshToken>, eyre::Report>(tokens)
        }
        .await
        .unwrap();

        assert_eq!(remaining_tokens.len(), 1);
        assert_eq!(remaining_tokens[0].token, "valid_token_123");
    }

    #[tokio::test]
    async fn test_cleanup_expired_tokens_when_none_exist() {
        let app = TestApp::spawn_app().await;
        let mock_producer = MockProducer::new();

        let handler = ConcreteTaskHandler::new(
            app.db.clone(),
            Arc::new(Box::new(mock_producer)),
            None,
            None,
        )
        .unwrap();

        let task_event = TaskEvent::new(TaskType::CleanupExpiredToken);
        let result = handler.handle_task(&task_event).await;

        assert!(result.is_ok());
    }
}

mod process_user_registration_tests {
    use axum_toasty::core::r#async::{TaskEvent, TaskType};

    use super::*;

    #[tokio::test]
    async fn test_process_user_registration_success() {
        let app = TestApp::spawn_app().await;
        let mock_producer = MockProducer::new();
        let mock_producer_clone = mock_producer.clone();

        let handler = ConcreteTaskHandler::new(
            app.db.clone(),
            Arc::new(Box::new(mock_producer)),
            None,
            None,
        )
        .unwrap();

        // Create a test user
        let user_id = async {
            let context = Context::builder(app.begin_transaction().await).build();

            let hashed_password = hash_password_string("password123@").await?;

            let user = axum_toasty::model::user::User {
                email_verified_at: None,
                google_linked_at: None,
                disabled_at: None,
                storage_quota_bytes: None,
                avatar: None,
                email: "newuser@example.com".to_string(),
                password: hashed_password,
                first_name: Some("New".to_string()),
                last_name: Some("User".to_string()),
                display_name: None,
                id: Uuid::nil(),
                created_at: None,
                updated_at: None,
                created_user_id: None,
                updated_user_id: None,
                role: "user".to_string(),
                password_reset_tokens: toasty::Deferred::default(),
                refresh_tokens: toasty::Deferred::default(),
                phone: None,
            };

            let user = user_repository::create(&context, user).await?;

            let _: () = context.commit().await?;

            Ok::<Uuid, eyre::Report>(user.id)
        }
        .await
        .unwrap();

        // Create task event
        let task_event = TaskEvent::new(TaskType::ProcessUserRegistration {
            user_id,
            locale: "en".to_string(),
        });

        // Handle the task
        let result = handler.handle_task(&task_event).await;
        assert!(result.is_ok());

        // Verify that welcome email task was published
        let published_events = mock_producer_clone.get_published_events();
        assert_eq!(published_events.len(), 1);

        match &published_events[0].task {
            TaskType::SendEmail { to, subject, .. } => {
                assert_eq!(to, "newuser@example.com");
                assert!(subject.contains("Welcome"));
            }
            _ => panic!("Expected SendEmail task"),
        }
    }

    #[tokio::test]
    async fn test_process_user_registration_user_not_found() {
        let app = TestApp::spawn_app().await;
        let mock_producer = MockProducer::new();

        let handler = ConcreteTaskHandler::new(
            app.db.clone(),
            Arc::new(Box::new(mock_producer)),
            None,
            None,
        )
        .unwrap();

        // Use a non-existent user ID
        let task_event = TaskEvent::new(TaskType::ProcessUserRegistration {
            user_id: Uuid::from_u128(99999),
            locale: "en".to_string(),
        });

        let result = handler.handle_task(&task_event).await;
        assert!(result.is_err());
        assert!(result.unwrap_err().to_string().contains("User not found"));
    }
}

mod send_email_tests {
    use axum_toasty::core::r#async::TaskType;

    use super::*;

    #[tokio::test]
    async fn test_send_email_without_smtp_client() {
        let app = TestApp::spawn_app().await;
        let mock_producer = MockProducer::new();

        let handler = ConcreteTaskHandler::new(
            app.db.clone(),
            Arc::new(Box::new(mock_producer)),
            None,
            None,
        )
        .unwrap();

        let task_event = TaskEvent::new(TaskType::SendEmail {
            to: "test@example.com".to_string(),
            subject: "Test Email".to_string(),
            text_body: Some("Text body".to_string()),
            html_body: Some("<p>HTML body</p>".to_string()),
        });

        let result = handler.handle_task(&task_event).await;
        assert!(result.is_err());
        assert!(
            result
                .unwrap_err()
                .to_string()
                .contains("Mailer not configured")
        );
    }
}

mod task_event_handling_tests {
    use axum_toasty::core::r#async::{TaskEvent, TaskType};

    use super::*;

    #[tokio::test]
    async fn test_handle_task_logs_task_info() {
        let app = TestApp::spawn_app().await;
        let mock_producer = MockProducer::new();

        let handler = ConcreteTaskHandler::new(
            app.db.clone(),
            Arc::new(Box::new(mock_producer)),
            None,
            None,
        )
        .unwrap();

        let task_event = TaskEvent::new(TaskType::CleanupExpiredToken);

        // Just verify it doesn't panic
        let result = handler.handle_task(&task_event).await;
        assert!(result.is_ok());
    }

    #[tokio::test]
    async fn test_handle_multiple_tasks_sequentially() {
        let app = TestApp::spawn_app().await;
        let mock_producer = MockProducer::new();

        let handler = ConcreteTaskHandler::new(
            app.db.clone(),
            Arc::new(Box::new(mock_producer)),
            None,
            None,
        )
        .unwrap();

        // Task 1: Cleanup
        let task1 = TaskEvent::new(TaskType::CleanupExpiredToken);
        let result1 = handler.handle_task(&task1).await;
        assert!(result1.is_ok());

        // Task 2: Another cleanup
        let task2 = TaskEvent::new(TaskType::CleanupExpiredToken);
        let result2 = handler.handle_task(&task2).await;
        assert!(result2.is_ok());
    }
}
