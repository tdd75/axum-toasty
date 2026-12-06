#[cfg(test)]
mod update_profile_use_case_tests {
    use crate::setup::app::TestApp;
    use axum_toasty::{
        core::context::Context,
        dto::{auth_dto::UpdateProfileDTO, user_dto::UserCreateDTO},
        use_case::user::{create_user_use_case, update_profile_use_case},
    };

    #[tokio::test]
    async fn test_update_profile_success() {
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

        // Convert to user model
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

        // Update profile
        let update_dto = UpdateProfileDTO {
            first_name: Some("Jane".to_string()),
            last_name: Some("Smith".to_string()),
            display_name: None,
            phone: Some("+19876543210".to_string()),
            avatar_upload_id: None,
        };
        let fields = vec![
            "first_name".to_string(),
            "last_name".to_string(),
            "phone".to_string(),
        ];

        let result = update_profile_use_case::execute(&context, update_dto, fields).await;

        assert!(result.is_ok());
        let response = result.unwrap();
        assert_eq!(response.status.as_u16(), 200);

        // Verify updated data
        let profile = response.data;
        assert_eq!(profile.first_name, Some("Jane".to_string()));
        assert_eq!(profile.last_name, Some("Smith".to_string()));
        assert_eq!(profile.phone, Some("+19876543210".to_string()));
        assert_eq!(profile.email, created_user.email);
    }

    #[tokio::test]
    async fn test_update_profile_without_user_context() {
        let test_app = TestApp::spawn_app().await;
        let context = Context::builder(test_app.begin_transaction().await).build();

        let update_dto = UpdateProfileDTO {
            first_name: Some("Test".to_string()),
            last_name: None,
            display_name: None,
            phone: None,
            avatar_upload_id: None,
        };
        let fields = vec!["first_name".to_string()];

        let result = update_profile_use_case::execute(&context, update_dto, fields).await;

        assert!(result.is_err());
        let error = result.unwrap_err();
        assert_eq!(error.status, axum::http::StatusCode::UNAUTHORIZED);
    }
}
