#[cfg(test)]
mod get_profile_use_case_tests {
    use crate::setup::app::TestApp;
    use axum_toasty::{
        core::context::Context,
        dto::user_dto::UserCreateDTO,
        use_case::user::{create_user_use_case, get_profile_use_case},
    };

    #[tokio::test]
    async fn test_get_profile_success() {
        let test_app = TestApp::spawn_app().await;
        let mut context = Context::builder(test_app.begin_transaction().await).build();

        // Create test user
        let user_dto = UserCreateDTO {
            role: None,
            email: "test@example.com".to_string(),
            password: "password123@".to_string(),
            first_name: Some("John".to_string()),
            last_name: Some("Doe".to_string()),
            phone: Some("+11234567890".to_string()),
        };
        let created_user = create_user_use_case::execute(&context, user_dto)
            .await
            .unwrap()
            .data;

        // Convert to user model (simulate what auth middleware would provide)
        let user_model = axum_toasty::model::user::User {
            email_verified_at: None,
            google_linked_at: None,
            disabled_at: None,
            storage_quota_bytes: None,
            avatar: None,
            id: created_user.id,
            email: created_user.email.clone(),
            password: "hashed_password".to_string(), // Not exposed in response
            role: "User".to_string(),
            first_name: created_user.first_name.clone(),
            last_name: created_user.last_name.clone(),
            display_name: None,
            phone: created_user.phone.clone(),
            created_at: created_user.created_at.clone(),
            updated_at: created_user.updated_at.clone(),
            created_user_id: None,
            updated_user_id: None,
            password_reset_tokens: toasty::Deferred::default(),
            refresh_tokens: toasty::Deferred::default(),
        };

        // Create context with the user
        context.user = Some(user_model);

        // Execute get_profile
        let result = get_profile_use_case::execute(&context).await;

        assert!(result.is_ok());
        let response = result.unwrap();
        assert_eq!(response.status.as_u16(), 200);

        // Verify returned data
        let user_data = response.data;
        assert_eq!(user_data.id, created_user.id);
        assert_eq!(user_data.email, created_user.email);
        assert_eq!(user_data.first_name, created_user.first_name);
        assert_eq!(user_data.last_name, created_user.last_name);
        assert_eq!(user_data.phone, created_user.phone);
        assert_eq!(user_data.created_at, created_user.created_at);
        assert_eq!(user_data.updated_at, created_user.updated_at);
    }

    #[tokio::test]
    async fn test_get_profile_with_minimal_user_data() {
        let test_app = TestApp::spawn_app().await;
        let mut context = Context::builder(test_app.begin_transaction().await).build();

        // Create user with minimal data
        let user_dto = UserCreateDTO {
            role: None,
            email: "minimal@example.com".to_string(),
            password: "password123@".to_string(),
            first_name: None,
            last_name: None,
            phone: None,
        };
        let created_user = create_user_use_case::execute(&context, user_dto)
            .await
            .unwrap()
            .data;

        let user_model = axum_toasty::model::user::User {
            email_verified_at: None,
            google_linked_at: None,
            disabled_at: None,
            storage_quota_bytes: None,
            avatar: None,
            id: created_user.id,
            email: created_user.email.clone(),
            password: "hashed_password".to_string(),
            role: "User".to_string(),
            first_name: created_user.first_name.clone(),
            last_name: created_user.last_name.clone(),
            display_name: None,
            phone: created_user.phone.clone(),
            created_at: created_user.created_at.clone(),
            updated_at: created_user.updated_at.clone(),
            created_user_id: None,
            updated_user_id: None,
            password_reset_tokens: toasty::Deferred::default(),
            refresh_tokens: toasty::Deferred::default(),
        };

        // Create context with the user
        context.user = Some(user_model);

        let result = get_profile_use_case::execute(&context).await;

        assert!(result.is_ok());
        let response = result.unwrap();
        assert_eq!(response.status.as_u16(), 200);

        let user_data = response.data;
        assert_eq!(user_data.email, "minimal@example.com");
        assert_eq!(user_data.first_name, None);
        assert_eq!(user_data.last_name, None);
        assert_eq!(user_data.phone, None);
    }

    #[tokio::test]
    async fn test_get_profile_preserves_user_model_data() {
        let test_app = TestApp::spawn_app().await;
        let mut context = Context::builder(test_app.begin_transaction().await).build();

        // Create user with specific data
        let user_dto = UserCreateDTO {
            role: None,
            email: "preserve@example.com".to_string(),
            password: "password123@".to_string(),
            first_name: Some("Preserve".to_string()),
            last_name: Some("Data".to_string()),
            phone: Some("+15555555555".to_string()),
        };
        let created_user = create_user_use_case::execute(&context, user_dto)
            .await
            .unwrap()
            .data;

        let user_model = axum_toasty::model::user::User {
            email_verified_at: None,
            google_linked_at: None,
            disabled_at: None,
            storage_quota_bytes: None,
            avatar: None,
            id: created_user.id,
            email: created_user.email.clone(),
            password: "secret_hashed_password".to_string(), // This should NOT be in response
            role: "User".to_string(),
            first_name: created_user.first_name.clone(),
            last_name: created_user.last_name.clone(),
            display_name: None,
            phone: created_user.phone.clone(),
            created_at: created_user.created_at.clone(),
            updated_at: created_user.updated_at.clone(),
            created_user_id: None,
            updated_user_id: None,
            password_reset_tokens: toasty::Deferred::default(),
            refresh_tokens: toasty::Deferred::default(),
        };

        // Create context with the user
        context.user = Some(user_model);

        let result = get_profile_use_case::execute(&context).await;

        assert!(result.is_ok());
        let response = result.unwrap();
        let user_data = response.data;

        // Verify exact data preservation
        assert_eq!(user_data.id, created_user.id);
        assert_eq!(user_data.email, created_user.email);
        assert_eq!(user_data.first_name, created_user.first_name);
        assert_eq!(user_data.last_name, created_user.last_name);
        assert_eq!(user_data.phone, created_user.phone);
        assert_eq!(user_data.created_at, created_user.created_at);
        assert_eq!(user_data.updated_at, created_user.updated_at);

        // Make sure password is never exposed in UserDTO
        use serde_json;
        let serialized = serde_json::to_string(&user_data).unwrap();
        assert!(!serialized.contains("\"password\""));
        assert!(!serialized.contains("secret_hashed_password"));
    }

    #[tokio::test]
    async fn test_get_profile_without_user_context() {
        let test_app = TestApp::spawn_app().await;
        let context = Context::builder(test_app.begin_transaction().await).build();

        let result = get_profile_use_case::execute(&context).await;

        assert!(result.is_err());
        let error = result.unwrap_err();
        assert_eq!(error.status, axum::http::StatusCode::UNAUTHORIZED);
    }
}
