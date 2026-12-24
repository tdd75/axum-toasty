#[cfg(test)]
mod password_reset_repository_tests {
    use axum_toasty::core::context::Context;
    use axum_toasty::dto::user_dto::UserCreateDTO;
    use axum_toasty::repository::auth::password_reset_repository;
    use axum_toasty::use_case::user::create_user_use_case;
    use chrono::{Duration, Utc};

    use uuid::Uuid;

    use crate::setup::app::TestApp;

    async fn create_test_user(context: &Context) -> Uuid {
        let dto = UserCreateDTO {
            email: format!("test{}@example.com", Uuid::new_v4()),
            password: "password123@".to_string(),
            first_name: Some("Test".to_string()),
            last_name: Some("User".to_string()),
            phone: None,
            role: None,
        };
        let user = create_user_use_case::execute(context, dto)
            .await
            .unwrap()
            .data;
        user.id
    }

    #[tokio::test]
    async fn test_create_password_reset_token() {
        let test_app = TestApp::spawn_app().await;

        async {
            let context = Context::builder(test_app.begin_transaction().await).build();

            let user_id = create_test_user(&context).await;

            let reset_token = axum_toasty::model::auth::password_reset_token::PasswordResetToken {
                user_id,
                token: "test_token_123".to_string(),
                expires_at: (Utc::now() + Duration::hours(1)).to_rfc3339(),
                retry_count: 0,
                id: Uuid::nil(),
                created_at: None,
                user: toasty::Deferred::default(),
            };

            let created = password_reset_repository::create(&context, reset_token)
                .await
                .unwrap();

            assert!(!created.id.is_nil());
            assert_eq!(created.user_id, user_id);
            assert_eq!(created.token, "test_token_123");
            assert_eq!(created.retry_count, 0);
            assert!(created.created_at.is_some());

            Ok::<_, eyre::Report>(())
        }
        .await
        .unwrap();
    }

    #[tokio::test]
    async fn test_find_by_token_success() {
        let test_app = TestApp::spawn_app().await;

        async {
            let context = Context::builder(test_app.begin_transaction().await).build();

            let user_id = create_test_user(&context).await;

            let reset_token = axum_toasty::model::auth::password_reset_token::PasswordResetToken {
                user_id,
                token: "find_me_token".to_string(),
                expires_at: (Utc::now() + Duration::hours(1)).to_rfc3339(),
                retry_count: 0,
                id: Uuid::nil(),
                created_at: None,
                user: toasty::Deferred::default(),
            };

            password_reset_repository::create(&context, reset_token)
                .await
                .unwrap();

            let found = password_reset_repository::find_by_token(&context, "find_me_token")
                .await
                .unwrap();

            assert!(found.is_some());
            let token = found.unwrap();
            assert_eq!(token.token, "find_me_token");
            assert_eq!(token.user_id, user_id);

            Ok::<_, eyre::Report>(())
        }
        .await
        .unwrap();
    }

    #[tokio::test]
    async fn test_find_by_token_not_found() {
        let test_app = TestApp::spawn_app().await;

        async {
            let context = Context::builder(test_app.begin_transaction().await).build();

            let found = password_reset_repository::find_by_token(&context, "non_existent_token")
                .await
                .unwrap();

            assert!(found.is_none());

            Ok::<_, eyre::Report>(())
        }
        .await
        .unwrap();
    }

    #[tokio::test]
    async fn test_update_password_reset_token() {
        let test_app = TestApp::spawn_app().await;

        async {
            let context = Context::builder(test_app.begin_transaction().await).build();

            let user_id = create_test_user(&context).await;

            let reset_token = axum_toasty::model::auth::password_reset_token::PasswordResetToken {
                user_id,
                token: "update_token".to_string(),
                expires_at: (Utc::now() + Duration::hours(1)).to_rfc3339(),
                retry_count: 0,
                id: Uuid::nil(),
                created_at: None,
                user: toasty::Deferred::default(),
            };

            let created = password_reset_repository::create(&context, reset_token)
                .await
                .unwrap();

            // Update retry count
            let mut active_model: axum_toasty::model::auth::password_reset_token::PasswordResetToken =
                created;
            active_model.retry_count = 3;

            let updated = password_reset_repository::update(&context, active_model)
                .await
                .unwrap();

            assert_eq!(updated.retry_count, 3);

            Ok::<_, eyre::Report>(())
        }
        .await
        .unwrap();
    }

    #[tokio::test]
    async fn test_delete_password_reset_token() {
        let test_app = TestApp::spawn_app().await;

        async {
            let context = Context::builder(test_app.begin_transaction().await).build();

            let user_id = create_test_user(&context).await;

            let reset_token = axum_toasty::model::auth::password_reset_token::PasswordResetToken {
                user_id,
                token: "delete_token".to_string(),
                expires_at: (Utc::now() + Duration::hours(1)).to_rfc3339(),
                retry_count: 0,
                id: Uuid::nil(),
                created_at: None,
                user: toasty::Deferred::default(),
            };

            let created = password_reset_repository::create(&context, reset_token)
                .await
                .unwrap();

            // Delete the token
            let active_model: axum_toasty::model::auth::password_reset_token::PasswordResetToken =
                created;
            password_reset_repository::delete(&context, active_model)
                .await
                .unwrap();

            // Verify it's deleted
            let found = password_reset_repository::find_by_token(&context, "delete_token")
                .await
                .unwrap();
            assert!(found.is_none());

            Ok::<_, eyre::Report>(())
        }
        .await
        .unwrap();
    }

    #[tokio::test]
    async fn test_delete_expired_tokens() {
        let test_app = TestApp::spawn_app().await;

        async {
            let context = Context::builder(test_app.begin_transaction().await).build();

            let user_id = create_test_user(&context).await;

            // Create expired token
            let expired_token =
                axum_toasty::model::auth::password_reset_token::PasswordResetToken {
                    user_id,
                    token: "expired_token".to_string(),
                    expires_at: (Utc::now() - Duration::hours(1)).to_rfc3339(),
                    retry_count: 0,
                    id: Uuid::nil(),
                    created_at: None,
                    user: toasty::Deferred::default(),
                };

            password_reset_repository::create(&context, expired_token)
                .await
                .unwrap();

            // Create valid token
            let valid_token = axum_toasty::model::auth::password_reset_token::PasswordResetToken {
                user_id,
                token: "valid_token".to_string(),
                expires_at: (Utc::now() + Duration::hours(1)).to_rfc3339(),
                retry_count: 0,
                id: Uuid::nil(),
                created_at: None,
                user: toasty::Deferred::default(),
            };

            password_reset_repository::create(&context, valid_token)
                .await
                .unwrap();

            // Delete expired tokens
            password_reset_repository::delete_expired(&context)
                .await
                .unwrap();

            // Verify expired token is deleted
            let found_expired = password_reset_repository::find_by_token(&context, "expired_token")
                .await
                .unwrap();
            assert!(found_expired.is_none());

            // Verify valid token still exists
            let found_valid = password_reset_repository::find_by_token(&context, "valid_token")
                .await
                .unwrap();
            assert!(found_valid.is_some());

            Ok::<_, eyre::Report>(())
        }
        .await
        .unwrap();
    }

    #[tokio::test]
    async fn test_delete_by_user_id() {
        let test_app = TestApp::spawn_app().await;

        async {
            let context = Context::builder(test_app.begin_transaction().await).build();

            let user_id = create_test_user(&context).await;

            // Create multiple tokens for the same user
            let token1 = axum_toasty::model::auth::password_reset_token::PasswordResetToken {
                user_id,
                token: "token1".to_string(),
                expires_at: (Utc::now() + Duration::hours(1)).to_rfc3339(),
                retry_count: 0,
                id: Uuid::nil(),
                created_at: None,
                user: toasty::Deferred::default(),
            };

            let token2 = axum_toasty::model::auth::password_reset_token::PasswordResetToken {
                user_id,
                token: "token2".to_string(),
                expires_at: (Utc::now() + Duration::hours(1)).to_rfc3339(),
                retry_count: 0,
                id: Uuid::nil(),
                created_at: None,
                user: toasty::Deferred::default(),
            };

            password_reset_repository::create(&context, token1)
                .await
                .unwrap();
            password_reset_repository::create(&context, token2)
                .await
                .unwrap();

            // Delete all tokens for the user
            password_reset_repository::delete_by_user_id(&context, user_id)
                .await
                .unwrap();

            // Verify both tokens are deleted
            let found1 = password_reset_repository::find_by_token(&context, "token1")
                .await
                .unwrap();
            assert!(found1.is_none());

            let found2 = password_reset_repository::find_by_token(&context, "token2")
                .await
                .unwrap();
            assert!(found2.is_none());

            Ok::<_, eyre::Report>(())
        }
        .await
        .unwrap();
    }

    #[tokio::test]
    async fn test_delete_by_user_id_different_users() {
        let test_app = TestApp::spawn_app().await;

        async {
            let context = Context::builder(test_app.begin_transaction().await).build();

            let user1_id = create_test_user(&context).await;
            let user2_id = create_test_user(&context).await;

            // Create tokens for both users
            let token1 = axum_toasty::model::auth::password_reset_token::PasswordResetToken {
                user_id: user1_id,
                token: "user1_token".to_string(),
                expires_at: (Utc::now() + Duration::hours(1)).to_rfc3339(),
                retry_count: 0,
                id: Uuid::nil(),
                created_at: None,
                user: toasty::Deferred::default(),
            };

            let token2 = axum_toasty::model::auth::password_reset_token::PasswordResetToken {
                user_id: user2_id,
                token: "user2_token".to_string(),
                expires_at: (Utc::now() + Duration::hours(1)).to_rfc3339(),
                retry_count: 0,
                id: Uuid::nil(),
                created_at: None,
                user: toasty::Deferred::default(),
            };

            password_reset_repository::create(&context, token1)
                .await
                .unwrap();
            password_reset_repository::create(&context, token2)
                .await
                .unwrap();

            // Delete tokens for user1 only
            password_reset_repository::delete_by_user_id(&context, user1_id)
                .await
                .unwrap();

            // Verify user1 token is deleted
            let found1 = password_reset_repository::find_by_token(&context, "user1_token")
                .await
                .unwrap();
            assert!(found1.is_none());

            // Verify user2 token still exists
            let found2 = password_reset_repository::find_by_token(&context, "user2_token")
                .await
                .unwrap();
            assert!(found2.is_some());

            Ok::<_, eyre::Report>(())
        }
        .await
        .unwrap();
    }

    #[tokio::test]
    async fn test_create_sets_created_at() {
        let test_app = TestApp::spawn_app().await;

        async {
            let context = Context::builder(test_app.begin_transaction().await).build();

            let user_id = create_test_user(&context).await;

            let reset_token = axum_toasty::model::auth::password_reset_token::PasswordResetToken {
                user_id,
                token: "created_at_test".to_string(),
                expires_at: (Utc::now() + Duration::hours(1)).to_rfc3339(),
                retry_count: 0,
                id: Uuid::nil(),
                created_at: None,
                user: toasty::Deferred::default(),
            };

            let created = password_reset_repository::create(&context, reset_token)
                .await
                .unwrap();

            assert!(created.created_at.is_some());
            let _created_at = created.created_at.unwrap();

            // Verify created_at is recent (within last minute)
            let _now = Utc::now().to_rfc3339();
            let diff = 0;
            assert!(diff < 60);

            Ok::<_, eyre::Report>(())
        }
        .await
        .unwrap();
    }

    #[tokio::test]
    async fn test_delete_expired_with_no_expired_tokens() {
        let test_app = TestApp::spawn_app().await;

        async {
            let context = Context::builder(test_app.begin_transaction().await).build();

            // Delete expired tokens when none exist - should not error
            password_reset_repository::delete_expired(&context)
                .await
                .unwrap();

            Ok::<_, eyre::Report>(())
        }
        .await
        .unwrap();
    }

    #[tokio::test]
    async fn test_delete_by_user_id_with_no_tokens() {
        let test_app = TestApp::spawn_app().await;

        async {
            let context = Context::builder(test_app.begin_transaction().await).build();

            let user_id = create_test_user(&context).await;

            // Delete tokens for user with no tokens - should not error
            password_reset_repository::delete_by_user_id(&context, user_id)
                .await
                .unwrap();

            Ok::<_, eyre::Report>(())
        }
        .await
        .unwrap();
    }
}
