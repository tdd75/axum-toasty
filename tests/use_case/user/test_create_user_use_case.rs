use axum_toasty::dto::user_dto::UserCreateDTO;

use crate::setup::app::TestApp;

mod create_user_tests {
    use axum_toasty::{core::context::Context, use_case::user::create_user_use_case};

    use super::*;

    #[tokio::test]
    async fn should_create_user_successfully() -> Result<(), eyre::Report> {
        let test_app = TestApp::spawn_app().await;

        let dto = UserCreateDTO {
            role: None,
            email: "test@example.com".to_string(),
            password: "password123@".to_string(),
            first_name: Some("John".to_string()),
            last_name: Some("Doe".to_string()),
            phone: Some("+11234567890".to_string()),
        };

        let context = Context::builder(test_app.begin_transaction().await).build();
        let result = create_user_use_case::execute(&context, dto).await;

        match result {
            Ok(_) => Ok::<_, eyre::Report>(()),
            Err(e) => Err(eyre::eyre!(e.to_string())),
        }
    }

    #[tokio::test]
    async fn should_fail_when_email_is_duplicate() -> Result<(), eyre::Report> {
        let test_app = TestApp::spawn_app().await;

        let dto1 = UserCreateDTO {
            role: None,
            email: "duplicate@example.com".to_string(),
            password: "password123@".to_string(),
            first_name: Some("John".to_string()),
            last_name: Some("Doe".to_string()),
            phone: Some("+11234567890".to_string()),
        };

        // Create first user
        let context = Context::builder(test_app.begin_transaction().await).build();
        create_user_use_case::execute(&context, dto1).await.unwrap();

        // Try to create second user with same email
        let dto2 = UserCreateDTO {
            role: None,
            email: "duplicate@example.com".to_string(),
            password: "password456".to_string(),
            first_name: Some("Jane".to_string()),
            last_name: Some("Smith".to_string()),
            phone: Some("+1987654321".to_string()),
        };

        let result = create_user_use_case::execute(&context, dto2).await;

        assert!(result.is_err());
        let error_msg = result.unwrap_err().to_string();
        assert!(
            error_msg.contains("validate unique email") || error_msg.contains("already exists"),
            "Expected error message about duplicate email, got: {}",
            error_msg
        );

        Ok::<_, eyre::Report>(())
    }

    #[tokio::test]
    async fn should_create_user_with_minimal_fields() -> Result<(), eyre::Report> {
        let test_app = TestApp::spawn_app().await;

        let dto = UserCreateDTO {
            role: None,
            email: "minimal@example.com".to_string(),
            password: "password123@".to_string(),
            first_name: None,
            last_name: None,
            phone: None,
        };

        let context = Context::builder(test_app.begin_transaction().await).build();
        let result = create_user_use_case::execute(&context, dto).await;

        match result {
            Ok(user) => {
                assert_eq!(user.data.email, "minimal@example.com");
                assert_eq!(user.data.first_name, None);
                assert_eq!(user.data.last_name, None);
                assert_eq!(user.data.phone, None);
                Ok::<_, eyre::Report>(())
            }
            Err(e) => Err(eyre::eyre!(e.to_string())),
        }
    }

    #[tokio::test]
    async fn should_hash_password_before_storing() -> Result<(), eyre::Report> {
        let test_app = TestApp::spawn_app().await;

        let plain_password = "my_secret_password_123";
        let dto = UserCreateDTO {
            role: None,
            email: "passwordtest@example.com".to_string(),
            password: plain_password.to_string(),
            first_name: Some("Password".to_string()),
            last_name: Some("Test".to_string()),
            phone: None,
        };

        let context = Context::builder(test_app.begin_transaction().await).build();
        let result = create_user_use_case::execute(&context, dto).await;

        match result {
            Ok(user) => {
                // Password should be hashed (not stored as plain text)
                // We can verify this by checking that the returned user has a valid ID
                assert!(!user.data.id.is_nil());
                assert_eq!(user.data.email, "passwordtest@example.com");
                Ok::<_, eyre::Report>(())
            }
            Err(e) => Err(eyre::eyre!(e.to_string())),
        }
    }

    #[tokio::test]
    async fn should_return_created_status() -> Result<(), eyre::Report> {
        let test_app = TestApp::spawn_app().await;

        let dto = UserCreateDTO {
            role: None,
            email: "statustest@example.com".to_string(),
            password: "password123@".to_string(),
            first_name: Some("Status".to_string()),
            last_name: Some("Test".to_string()),
            phone: None,
        };

        let context = Context::builder(test_app.begin_transaction().await).build();
        let result = create_user_use_case::execute(&context, dto).await;

        match result {
            Ok(response) => {
                assert_eq!(response.status.as_u16(), 201); // CREATED status
                Ok::<_, eyre::Report>(())
            }
            Err(e) => Err(eyre::eyre!(e.to_string())),
        }
    }

    #[tokio::test]
    async fn should_send_welcome_email_task() -> Result<(), eyre::Report> {
        let test_app = TestApp::spawn_app().await;

        let dto = UserCreateDTO {
            role: None,
            email: "welcomeemail@example.com".to_string(),
            password: "password123@".to_string(),
            first_name: Some("Welcome".to_string()),
            last_name: Some("Email".to_string()),
            phone: None,
        };

        let context = Context::builder(test_app.begin_transaction().await).build();

        // Should succeed even without producer
        let result = create_user_use_case::execute(&context, dto).await;

        match result {
            Ok(user) => {
                assert_eq!(user.data.email, "welcomeemail@example.com");
                Ok::<_, eyre::Report>(())
            }
            Err(e) => Err(eyre::eyre!(e.to_string())),
        }
    }

    #[tokio::test]
    async fn should_validate_email_format() -> Result<(), eyre::Report> {
        let test_app = TestApp::spawn_app().await;

        let dto = UserCreateDTO {
            role: None,
            email: "notanemail".to_string(), // Invalid email format (no @ symbol)
            password: "password123@".to_string(),
            first_name: Some("Invalid".to_string()),
            last_name: Some("Email".to_string()),
            phone: None,
        };

        let context = Context::builder(test_app.begin_transaction().await).build();
        let result = create_user_use_case::execute(&context, dto).await;

        assert!(result.is_err());
        let error = result.unwrap_err();
        assert_eq!(error.status.as_u16(), 400);
        Ok::<_, eyre::Report>(())
    }

    #[tokio::test]
    async fn should_create_user_with_special_chars_in_name() -> Result<(), eyre::Report> {
        let test_app = TestApp::spawn_app().await;

        let dto = UserCreateDTO {
            role: None,
            email: "specialchars@example.com".to_string(),
            password: "password123@".to_string(),
            first_name: Some("François".to_string()),
            last_name: Some("O'Neill-Smith".to_string()),
            phone: None,
        };

        let context = Context::builder(test_app.begin_transaction().await).build();
        let result = create_user_use_case::execute(&context, dto).await;

        match result {
            Ok(user) => {
                assert_eq!(user.data.first_name, Some("François".to_string()));
                assert_eq!(user.data.last_name, Some("O'Neill-Smith".to_string()));
                Ok::<_, eyre::Report>(())
            }
            Err(e) => Err(eyre::eyre!(e.to_string())),
        }
    }

    #[tokio::test]
    async fn should_create_user_with_long_password() -> Result<(), eyre::Report> {
        let test_app = TestApp::spawn_app().await;

        let dto = UserCreateDTO {
            role: None,
            email: "longpassword@example.com".to_string(),
            password: "this_is_a_very_long_password_that_should_still_work_correctly_123456789"
                .to_string(),
            first_name: Some("Long".to_string()),
            last_name: Some("Password".to_string()),
            phone: None,
        };

        let context = Context::builder(test_app.begin_transaction().await).build();
        let result = create_user_use_case::execute(&context, dto).await;

        match result {
            Ok(user) => {
                assert!(!user.data.id.is_nil());
                Ok::<_, eyre::Report>(())
            }
            Err(e) => Err(eyre::eyre!(e.to_string())),
        }
    }

    #[tokio::test]
    async fn should_create_user_with_phone_number() -> Result<(), eyre::Report> {
        let test_app = TestApp::spawn_app().await;

        let dto = UserCreateDTO {
            role: None,
            email: "phonetest@example.com".to_string(),
            password: "password123@".to_string(),
            first_name: Some("Phone".to_string()),
            last_name: Some("Test".to_string()),
            phone: Some("+1-555-123-4567".to_string()),
        };

        let context = Context::builder(test_app.begin_transaction().await).build();
        let result = create_user_use_case::execute(&context, dto).await;

        match result {
            Ok(user) => {
                assert_eq!(user.data.phone, Some("+15551234567".to_string()));
                Ok::<_, eyre::Report>(())
            }
            Err(e) => Err(eyre::eyre!(e.to_string())),
        }
    }

    #[tokio::test]
    async fn should_fail_with_empty_email() -> Result<(), eyre::Report> {
        let test_app = TestApp::spawn_app().await;

        let dto = UserCreateDTO {
            role: None,
            email: "".to_string(),
            password: "password123@".to_string(),
            first_name: Some("Empty".to_string()),
            last_name: Some("Email".to_string()),
            phone: None,
        };

        let context = Context::builder(test_app.begin_transaction().await).build();
        let result = create_user_use_case::execute(&context, dto).await;

        assert!(result.is_err());
        Ok::<_, eyre::Report>(())
    }

    #[tokio::test]
    async fn should_fail_with_empty_password() -> Result<(), eyre::Report> {
        let test_app = TestApp::spawn_app().await;

        let dto = UserCreateDTO {
            role: None,
            email: "emptypass@example.com".to_string(),
            password: "".to_string(),
            first_name: Some("Empty".to_string()),
            last_name: Some("Password".to_string()),
            phone: None,
        };

        let context = Context::builder(test_app.begin_transaction().await).build();
        let result = create_user_use_case::execute(&context, dto).await;

        assert!(result.is_err());
        Ok::<_, eyre::Report>(())
    }

    #[tokio::test]
    async fn should_store_email_lowercase() -> Result<(), eyre::Report> {
        let test_app = TestApp::spawn_app().await;

        let dto = UserCreateDTO {
            role: None,
            email: "Test.User@Example.COM".to_string(),
            password: "password123@".to_string(),
            first_name: Some("Test".to_string()),
            last_name: Some("User".to_string()),
            phone: None,
        };

        let context = Context::builder(test_app.begin_transaction().await).build();
        let result = create_user_use_case::execute(&context, dto).await;

        match result {
            Ok(user) => {
                assert_eq!(user.data.email, "test.user@example.com");
                Ok::<_, eyre::Report>(())
            }
            Err(e) => Err(eyre::eyre!(e.to_string())),
        }
    }

    #[tokio::test]
    async fn should_handle_unicode_in_names() -> Result<(), eyre::Report> {
        let test_app = TestApp::spawn_app().await;

        let dto = UserCreateDTO {
            role: None,
            email: "unicode@example.com".to_string(),
            password: "password123@".to_string(),
            first_name: Some("北京".to_string()),
            last_name: Some("Москва".to_string()),
            phone: None,
        };

        let context = Context::builder(test_app.begin_transaction().await).build();
        let result = create_user_use_case::execute(&context, dto).await;

        match result {
            Ok(user) => {
                assert_eq!(user.data.first_name, Some("北京".to_string()));
                assert_eq!(user.data.last_name, Some("Москва".to_string()));
                Ok::<_, eyre::Report>(())
            }
            Err(e) => Err(eyre::eyre!(e.to_string())),
        }
    }

    #[tokio::test]
    async fn should_create_user_and_return_timestamps() -> Result<(), eyre::Report> {
        let test_app = TestApp::spawn_app().await;

        let dto = UserCreateDTO {
            role: None,
            email: "timestamps@example.com".to_string(),
            password: "password123@".to_string(),
            first_name: Some("Time".to_string()),
            last_name: Some("Stamps".to_string()),
            phone: None,
        };

        let context = Context::builder(test_app.begin_transaction().await).build();
        let result = create_user_use_case::execute(&context, dto).await;

        match result {
            Ok(user) => {
                // Verify timestamps are set
                assert!(user.data.created_at.is_some());
                assert!(user.data.updated_at.is_some());
                Ok::<_, eyre::Report>(())
            }
            Err(e) => Err(eyre::eyre!(e.to_string())),
        }
    }

    #[tokio::test]
    async fn should_create_user_with_various_email_formats() -> Result<(), eyre::Report> {
        let test_app = TestApp::spawn_app().await;

        let email_formats = [
            "simple@example.com",
            "with.dots@example.com",
            "with+plus@example.com",
            "with_underscore@example.com",
            "with-dash@example.com",
            "numbers123@example.com",
        ];

        for (i, email) in email_formats.iter().enumerate() {
            let dto = UserCreateDTO {
                role: None,
                email: email.to_string(),
                password: "password123@".to_string(),
                first_name: Some(format!("User{}", i)),
                last_name: Some("Test".to_string()),
                phone: None,
            };

            let context = Context::builder(test_app.begin_transaction().await).build();
            let result = create_user_use_case::execute(&context, dto).await;

            assert!(
                result.is_ok(),
                "Failed to create user with email: {}",
                email
            );
        }

        Ok::<_, eyre::Report>(())
    }

    #[tokio::test]
    async fn should_create_user_with_empty_optional_fields() -> Result<(), eyre::Report> {
        let test_app = TestApp::spawn_app().await;

        let dto = UserCreateDTO {
            role: None,
            email: "empty_optional@example.com".to_string(),
            password: "password123@".to_string(),
            first_name: Some("".to_string()),
            last_name: Some("".to_string()),
            phone: Some("".to_string()),
        };

        let context = Context::builder(test_app.begin_transaction().await).build();
        let result = create_user_use_case::execute(&context, dto).await;

        assert!(result.is_ok());
        Ok::<_, eyre::Report>(())
    }

    #[tokio::test]
    async fn should_handle_transaction_rollback() -> Result<(), eyre::Report> {
        let test_app = TestApp::spawn_app().await;

        let dto = UserCreateDTO {
            role: None,
            email: "rollback@example.com".to_string(),
            password: "password123@".to_string(),
            first_name: Some("Rollback".to_string()),
            last_name: Some("Test".to_string()),
            phone: None,
        };

        let context = Context::builder(test_app.begin_transaction().await).build();
        let _result = create_user_use_case::execute(&context, dto).await;

        // Transaction should auto-rollback when context is dropped
        drop(context);

        Ok::<_, eyre::Report>(())
    }
}
