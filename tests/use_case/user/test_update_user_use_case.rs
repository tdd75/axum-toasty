use axum_toasty::dto::user_dto::{UserCreateDTO, UserUpdateDTO};
use axum_toasty::use_case::user::update_user_use_case;
use uuid::Uuid;

use crate::setup::app::TestApp;

mod update_user_tests {
    use axum_toasty::{core::context::Context, use_case::user::create_user_use_case};

    use super::*;

    #[tokio::test]
    async fn should_update_all_user_fields() -> Result<(), eyre::Report> {
        let test_app = TestApp::spawn_app().await;
        let context = Context::builder(test_app.begin_transaction().await).build();

        // Create initial user
        let create_dto = UserCreateDTO {
            role: None,
            email: "update_all@example.com".to_string(),
            password: "old_password".to_string(),
            first_name: Some("Old".to_string()),
            last_name: Some("Name".to_string()),
            phone: Some("+11234567890".to_string()),
        };

        let created_user = create_user_use_case::execute(&context, create_dto).await?;

        let initial_updated_at = created_user.data.updated_at;

        // Update all fields
        let update_dto = UserUpdateDTO {
            email: Some("new_email@example.com".to_string()),
            first_name: Some("New".to_string()),
            last_name: Some("Updated".to_string()),
            phone: Some("+1987654321".to_string()),
        };

        let updated_user = update_user_use_case::execute(
            &context,
            created_user.data.id,
            update_dto,
            vec![
                "email".to_string(),
                "first_name".to_string(),
                "last_name".to_string(),
                "phone".to_string(),
            ],
        )
        .await?;

        // Verify all fields were updated
        assert_eq!(updated_user.data.email, "new_email@example.com");
        assert_eq!(updated_user.data.first_name.unwrap(), "New");
        assert_eq!(updated_user.data.last_name.unwrap(), "Updated");
        assert_eq!(updated_user.data.phone.unwrap(), "+1987654321");

        // Verify updated_at was changed
        assert_ne!(updated_user.data.updated_at, initial_updated_at);
        assert!(updated_user.data.updated_at > initial_updated_at);

        Ok::<_, eyre::Report>(())
    }

    #[tokio::test]
    async fn should_return_not_found_for_nonexistent_user() -> Result<(), eyre::Report> {
        let test_app = TestApp::spawn_app().await;
        let context = Context::builder(test_app.begin_transaction().await).build();

        let update_dto = UserUpdateDTO {
            email: Some("new@example.com".to_string()),
            first_name: None,
            last_name: None,
            phone: None,
        };

        let result = update_user_use_case::execute(
            &context,
            Uuid::from_u128(999999),
            update_dto,
            vec!["email".to_string()],
        )
        .await;

        assert!(result.is_err());
        let error = result.unwrap_err();
        assert_eq!(error.status.as_u16(), 404);

        Ok::<_, eyre::Report>(())
    }

    #[tokio::test]
    async fn should_reject_duplicate_email() -> Result<(), eyre::Report> {
        let test_app = TestApp::spawn_app().await;
        let context = Context::builder(test_app.begin_transaction().await).build();

        // Create two users
        let user1 = create_user_use_case::execute(
            &context,
            UserCreateDTO {
                role: None,
                email: "user1_dup@example.com".to_string(),
                password: "password123@".to_string(),
                first_name: Some("User1".to_string()),
                last_name: None,
                phone: None,
            },
        )
        .await?;

        let _user2 = create_user_use_case::execute(
            &context,
            UserCreateDTO {
                role: None,
                email: "user2_dup@example.com".to_string(),
                password: "password123@".to_string(),
                first_name: Some("User2".to_string()),
                last_name: None,
                phone: None,
            },
        )
        .await?;

        // Try to update user1's email to user2's email
        let update_dto = UserUpdateDTO {
            email: Some("user2_dup@example.com".to_string()),
            first_name: None,
            last_name: None,
            phone: None,
        };

        let result = update_user_use_case::execute(
            &context,
            user1.data.id,
            update_dto,
            vec!["email".to_string()],
        )
        .await;

        assert!(result.is_err());
        let error = result.unwrap_err();
        assert_eq!(error.status.as_u16(), 409);

        Ok::<_, eyre::Report>(())
    }

    #[tokio::test]
    async fn should_update_single_field_only() -> Result<(), eyre::Report> {
        let test_app = TestApp::spawn_app().await;
        let context = Context::builder(test_app.begin_transaction().await).build();

        let created = create_user_use_case::execute(
            &context,
            UserCreateDTO {
                role: None,
                email: "single_field@example.com".to_string(),
                password: "password123@".to_string(),
                first_name: Some("Original".to_string()),
                last_name: Some("Last".to_string()),
                phone: Some("+11234567890".to_string()),
            },
        )
        .await?;

        // Update only last_name, phone via fields vec
        let update_dto = UserUpdateDTO {
            email: None,
            first_name: None,
            last_name: Some("NewLast".to_string()),
            phone: Some("+19999999999".to_string()),
        };

        let result = update_user_use_case::execute(
            &context,
            created.data.id,
            update_dto,
            vec!["last_name".to_string(), "phone".to_string()],
        )
        .await?;

        assert_eq!(result.data.last_name, Some("NewLast".to_string()));
        assert_eq!(result.data.phone, Some("+19999999999".to_string()));
        // email and first_name should remain unchanged
        assert_eq!(result.data.email, "single_field@example.com");
        assert_eq!(result.data.first_name, Some("Original".to_string()));

        Ok::<_, eyre::Report>(())
    }
}
