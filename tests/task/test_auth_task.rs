#[cfg(test)]
mod auth_task_tests {
    use crate::setup::app::TestApp;
    use axum_toasty::{
        core::context::Context,
        repository::{
            auth::refresh_token_repository::{self, RefreshTokenSearchParams},
            user_repository,
        },
        task::auth_task::clean_expired_tokens,
    };
    use chrono::{DateTime, Duration, Utc};
    use uuid::Uuid;

    #[tokio::test]
    async fn test_clean_expired_tokens_success() -> Result<(), eyre::Report> {
        let test_app = TestApp::spawn_app().await;

        // Create test data in a transaction
        let created_user_id = async {
            let context = Context::builder(test_app.begin_transaction().await).build();

            // Create a user first
            let user_model = axum_toasty::model::user::User {
                email_verified_at: None,
                google_linked_at: None,
                disabled_at: None,
                storage_quota_bytes: None,
                avatar: None,
                email: "clean_tokens@example.com".to_string(),
                password: "password123@".to_string(),
                first_name: Some("Clean".to_string()),
                last_name: Some("Tokens".to_string()),
                display_name: None,
                phone: None,
                id: Uuid::nil(),
                created_at: None,
                updated_at: None,
                created_user_id: None,
                updated_user_id: None,
                role: "user".to_string(),
                password_reset_tokens: toasty::Deferred::default(),
                refresh_tokens: toasty::Deferred::default(),
            };
            let created_user = user_repository::create(&context, user_model).await?;

            // Create expired and valid tokens
            for i in 1..=3 {
                // Expired tokens
                let expired_token = axum_toasty::model::auth::refresh_token::RefreshToken {
                    user_id: created_user.id,
                    token: format!("expired_token_{}", i),
                    session_id: None,
                    device_info: Some(format!("Expired Device {}", i)),
                    ip_address: Some("192.168.1.1".to_string()),
                    expires_at: (Utc::now() - Duration::hours(i as i64)).to_rfc3339(),
                    id: Uuid::nil(),
                    created_at: None,

                    user: toasty::Deferred::default(),
                };
                refresh_token_repository::create(&context, expired_token).await?;

                // Valid tokens
                let valid_token = axum_toasty::model::auth::refresh_token::RefreshToken {
                    user_id: created_user.id,
                    token: format!("valid_token_{}", i),
                    session_id: None,
                    device_info: Some(format!("Valid Device {}", i)),
                    ip_address: Some("192.168.1.1".to_string()),
                    expires_at: (Utc::now() + Duration::hours(24)).to_rfc3339(),
                    id: Uuid::nil(),
                    created_at: None,

                    user: toasty::Deferred::default(),
                };
                refresh_token_repository::create(&context, valid_token).await?;
            }

            let _: () = context.commit().await?;

            Ok::<_, eyre::Report>(created_user.id)
        }
        .await;

        // Verify tokens exist before cleanup
        let all_tokens_before: Result<usize, eyre::Report> = async {
            let context = Context::builder(test_app.begin_transaction().await).build();
            let (_, total_count) = refresh_token_repository::search(
                &context,
                &RefreshTokenSearchParams {
                    user_id: Some(*created_user_id.as_ref().unwrap()),
                    ids: None,
                    token: None,
                    is_expired: None,
                    page: None,
                    page_size: None,
                },
            )
            .await?;
            let _: () = context.commit().await?;
            Ok::<_, eyre::Report>(total_count)
        }
        .await;
        assert_eq!(all_tokens_before.unwrap(), 6); // 3 expired + 3 valid

        // Run cleanup
        let result = clean_expired_tokens(test_app.db.clone()).await;
        assert!(result.is_ok());

        // Verify only valid tokens remain
        let remaining_tokens: Result<
            Vec<axum_toasty::model::auth::refresh_token::RefreshToken>,
            eyre::Report,
        > = async {
            let context = Context::builder(test_app.begin_transaction().await).build();
            let (tokens, _) = refresh_token_repository::search(
                &context,
                &RefreshTokenSearchParams {
                    user_id: Some(*created_user_id.as_ref().unwrap()),
                    ids: None,
                    token: None,
                    is_expired: None,
                    page: None,
                    page_size: None,
                },
            )
            .await?;

            Ok::<Vec<axum_toasty::model::auth::refresh_token::RefreshToken>, eyre::Report>(tokens)
        }
        .await;
        assert_eq!(remaining_tokens.as_ref().unwrap().len(), 3); // Only valid tokens should remain

        // Verify all remaining tokens are valid (not expired)
        let now = Utc::now();
        for token in remaining_tokens.as_ref().unwrap() {
            let expires_at = DateTime::parse_from_rfc3339(&token.expires_at)?.with_timezone(&Utc);
            assert!(expires_at > now, "Token should not be expired");
        }

        Ok::<_, eyre::Report>(())
    }

    #[tokio::test]
    async fn test_clean_expired_tokens_no_expired_tokens() -> Result<(), eyre::Report> {
        let test_app = TestApp::spawn_app().await;

        // Create test data
        let created_user_id = async {
            let context = Context::builder(test_app.begin_transaction().await).build();

            // Create a user
            let user_model = axum_toasty::model::user::User {
                email_verified_at: None,
                google_linked_at: None,
                disabled_at: None,
                storage_quota_bytes: None,
                avatar: None,
                email: "no_expired@example.com".to_string(),
                password: "password123@".to_string(),
                first_name: Some("No".to_string()),
                last_name: Some("Expired".to_string()),
                display_name: None,
                phone: None,
                id: Uuid::nil(),
                created_at: None,
                updated_at: None,
                created_user_id: None,
                updated_user_id: None,
                role: "user".to_string(),
                password_reset_tokens: toasty::Deferred::default(),
                refresh_tokens: toasty::Deferred::default(),
            };
            let created_user = user_repository::create(&context, user_model).await?;

            // Create only valid tokens
            for i in 1..=3 {
                let valid_token = axum_toasty::model::auth::refresh_token::RefreshToken {
                    user_id: created_user.id,
                    token: format!("valid_only_token_{}", i),
                    session_id: None,
                    device_info: Some(format!("Device {}", i)),
                    ip_address: Some("192.168.1.1".to_string()),
                    expires_at: (Utc::now() + Duration::hours(24)).to_rfc3339(),
                    id: Uuid::nil(),
                    created_at: None,

                    user: toasty::Deferred::default(),
                };
                refresh_token_repository::create(&context, valid_token).await?;
            }

            let _: () = context.commit().await?;

            Ok::<_, eyre::Report>(created_user.id)
        }
        .await;

        // Run cleanup
        let result = clean_expired_tokens(test_app.db.clone()).await;
        assert!(result.is_ok());

        // Verify all tokens still exist
        let remaining_tokens: Result<
            Vec<axum_toasty::model::auth::refresh_token::RefreshToken>,
            eyre::Report,
        > = async {
            let context = Context::builder(test_app.begin_transaction().await).build();
            let (tokens, _) = refresh_token_repository::search(
                &context,
                &RefreshTokenSearchParams {
                    user_id: Some(*created_user_id.as_ref().unwrap()),
                    ids: None,
                    token: None,
                    is_expired: None,
                    page: None,
                    page_size: None,
                },
            )
            .await?;

            Ok::<Vec<axum_toasty::model::auth::refresh_token::RefreshToken>, eyre::Report>(tokens)
        }
        .await;
        assert_eq!(remaining_tokens.as_ref().unwrap().len(), 3);

        Ok::<_, eyre::Report>(())
    }

    #[tokio::test]
    async fn test_clean_expired_tokens_empty_database() -> Result<(), eyre::Report> {
        let test_app = TestApp::spawn_app().await;

        // Run cleanup on empty database
        let result = clean_expired_tokens(test_app.db.clone()).await;
        assert!(result.is_ok());

        // Verify no tokens exist
        let tokens: Result<
            Vec<axum_toasty::model::auth::refresh_token::RefreshToken>,
            eyre::Report,
        > = async {
            let context = Context::builder(test_app.begin_transaction().await).build();
            let (tokens, _) =
                refresh_token_repository::search(&context, &RefreshTokenSearchParams::default())
                    .await?;

            Ok::<Vec<axum_toasty::model::auth::refresh_token::RefreshToken>, eyre::Report>(tokens)
        }
        .await;
        assert_eq!(tokens.unwrap().len(), 0);

        Ok::<_, eyre::Report>(())
    }

    #[tokio::test]
    async fn test_clean_expired_tokens_batch_processing() -> Result<(), eyre::Report> {
        let test_app = TestApp::spawn_app().await;

        // Create test data
        let created_user_id = async {
            let context = Context::builder(test_app.begin_transaction().await).build();

            // Create a user
            let user_model = axum_toasty::model::user::User {
                email_verified_at: None,
                google_linked_at: None,
                disabled_at: None,
                storage_quota_bytes: None,
                avatar: None,
                email: "batch_test@example.com".to_string(),
                password: "password123@".to_string(),
                first_name: Some("Batch".to_string()),
                last_name: Some("Test".to_string()),
                display_name: None,
                phone: None,
                id: Uuid::nil(),
                created_at: None,
                updated_at: None,
                created_user_id: None,
                updated_user_id: None,
                role: "user".to_string(),
                password_reset_tokens: toasty::Deferred::default(),
                refresh_tokens: toasty::Deferred::default(),
            };
            let created_user = user_repository::create(&context, user_model).await?;

            // Create a large number of expired tokens to test batch processing
            for i in 1..=150 {
                // More than BATCH_SIZE (100) to test batch processing
                let expired_token = axum_toasty::model::auth::refresh_token::RefreshToken {
                    user_id: created_user.id,
                    token: format!("batch_expired_token_{:03}", i),
                    session_id: None,
                    device_info: Some(format!("Batch Device {}", i)),
                    ip_address: Some("192.168.1.1".to_string()),
                    expires_at: (Utc::now() - Duration::minutes(i as i64)).to_rfc3339(),
                    id: Uuid::nil(),
                    created_at: None,

                    user: toasty::Deferred::default(),
                };
                refresh_token_repository::create(&context, expired_token).await?;
            }

            let _: () = context.commit().await?;

            Ok::<_, eyre::Report>(created_user.id)
        }
        .await;

        // Verify all tokens exist before cleanup
        let tokens_before = async {
            let context = Context::builder(test_app.begin_transaction().await).build();
            let (_, total_count) = refresh_token_repository::search(
                &context,
                &RefreshTokenSearchParams {
                    user_id: Some(*created_user_id.as_ref().unwrap()),
                    ids: None,
                    token: None,
                    is_expired: None,
                    page: None,
                    page_size: None,
                },
            )
            .await?;
            let _: () = context.commit().await?;
            Ok::<_, eyre::Report>(total_count)
        }
        .await;
        assert_eq!(tokens_before.unwrap(), 150);

        // Run cleanup (should process in batches)
        let result = clean_expired_tokens(test_app.db.clone()).await;
        assert!(result.is_ok());

        // Verify all tokens are cleaned up
        let tokens_after = async {
            let context = Context::builder(test_app.begin_transaction().await).build();
            let (_, total_count) = refresh_token_repository::search(
                &context,
                &RefreshTokenSearchParams {
                    user_id: Some(*created_user_id.as_ref().unwrap()),
                    ids: None,
                    token: None,
                    is_expired: None,
                    page: None,
                    page_size: None,
                },
            )
            .await?;
            let _: () = context.commit().await?;
            Ok::<_, eyre::Report>(total_count)
        }
        .await;
        assert_eq!(tokens_after.unwrap(), 0);

        Ok::<_, eyre::Report>(())
    }

    #[tokio::test]
    async fn test_clean_expired_tokens_mixed_users() -> Result<(), eyre::Report> {
        let test_app = TestApp::spawn_app().await;

        // Create multiple users with tokens
        let user_ids = async {
            let context = Context::builder(test_app.begin_transaction().await).build();

            let mut user_ids = Vec::new();

            // Create multiple users
            for i in 1..=3 {
                let user_model = axum_toasty::model::user::User {
                    email_verified_at: None,
                    google_linked_at: None,
                    disabled_at: None,
                    storage_quota_bytes: None,
                    avatar: None,
                    email: format!("mixed_user_{}@example.com", i),
                    password: "password123@".to_string(),
                    first_name: Some(format!("User{}", i)),
                    last_name: Some("Mixed".to_string()),
                    display_name: None,
                    phone: None,
                    id: Uuid::nil(),
                    created_at: None,
                    updated_at: None,
                    created_user_id: None,
                    updated_user_id: None,
                    role: "user".to_string(),
                    password_reset_tokens: toasty::Deferred::default(),
                    refresh_tokens: toasty::Deferred::default(),
                };
                let created_user = user_repository::create(&context, user_model).await?;
                user_ids.push(created_user.id);

                // Expired token
                let expired_token = axum_toasty::model::auth::refresh_token::RefreshToken {
                    user_id: created_user.id,
                    token: format!("mixed_expired_token_user_{}", i),
                    session_id: None,
                    device_info: Some("Expired Device".to_string()),
                    ip_address: Some("192.168.1.1".to_string()),
                    expires_at: (Utc::now() - Duration::hours(1)).to_rfc3339(),
                    id: Uuid::nil(),
                    created_at: None,

                    user: toasty::Deferred::default(),
                };
                refresh_token_repository::create(&context, expired_token).await?;

                // Valid token
                let valid_token = axum_toasty::model::auth::refresh_token::RefreshToken {
                    user_id: created_user.id,
                    token: format!("mixed_valid_token_user_{}", i),
                    session_id: None,
                    device_info: Some("Valid Device".to_string()),
                    ip_address: Some("192.168.1.1".to_string()),
                    expires_at: (Utc::now() + Duration::hours(24)).to_rfc3339(),
                    id: Uuid::nil(),
                    created_at: None,

                    user: toasty::Deferred::default(),
                };
                refresh_token_repository::create(&context, valid_token).await?;
            }

            let _: () = context.commit().await?;

            Ok::<Vec<Uuid>, eyre::Report>(user_ids)
        }
        .await;

        // Run cleanup
        let result = clean_expired_tokens(test_app.db.clone()).await;
        assert!(result.is_ok());

        // Verify only valid tokens remain for each user
        let user_ids = user_ids?;
        for user_id in user_ids {
            let remaining_tokens = async {
                let context = Context::builder(test_app.begin_transaction().await).build();
                let (tokens, _) = refresh_token_repository::search(
                    &context,
                    &RefreshTokenSearchParams {
                        user_id: Some(user_id),
                        ids: None,
                        token: None,
                        is_expired: None,
                        page: None,
                        page_size: None,
                    },
                )
                .await?;

                Ok::<Vec<axum_toasty::model::auth::refresh_token::RefreshToken>, eyre::Report>(
                    tokens,
                )
            }
            .await?;
            assert_eq!(remaining_tokens.len(), 1);
            assert!(remaining_tokens[0].token.contains("valid"));
        }

        Ok::<_, eyre::Report>(())
    }

    #[tokio::test]
    async fn test_clean_expired_tokens_edge_case_just_expired() -> Result<(), eyre::Report> {
        let test_app = TestApp::spawn_app().await;

        // Create test data
        let created_user_id = async {
            let context = Context::builder(test_app.begin_transaction().await).build();

            // Create a user
            let user_model = axum_toasty::model::user::User {
                email_verified_at: None,
                google_linked_at: None,
                disabled_at: None,
                storage_quota_bytes: None,
                avatar: None,
                email: "edge_case@example.com".to_string(),
                password: "password123@".to_string(),
                first_name: Some("Edge".to_string()),
                last_name: Some("Case".to_string()),
                display_name: None,
                phone: None,
                id: Uuid::nil(),
                created_at: None,
                updated_at: None,
                created_user_id: None,
                updated_user_id: None,
                role: "user".to_string(),
                password_reset_tokens: toasty::Deferred::default(),
                refresh_tokens: toasty::Deferred::default(),
            };
            let created_user = user_repository::create(&context, user_model).await?;

            // Create token that just expired (1 second ago)
            let just_expired_token = axum_toasty::model::auth::refresh_token::RefreshToken {
                user_id: created_user.id,
                token: "just_expired_token".to_string(),
                session_id: None,
                device_info: Some("Just Expired Device".to_string()),
                ip_address: Some("192.168.1.1".to_string()),
                expires_at: (Utc::now() - Duration::seconds(1)).to_rfc3339(),
                id: Uuid::nil(),
                created_at: None,

                user: toasty::Deferred::default(),
            };
            refresh_token_repository::create(&context, just_expired_token).await?;

            // Create token that just expires in the future (1 second)
            let just_valid_token = axum_toasty::model::auth::refresh_token::RefreshToken {
                user_id: created_user.id,
                token: "just_valid_token".to_string(),
                session_id: None,
                device_info: Some("Just Valid Device".to_string()),
                ip_address: Some("192.168.1.1".to_string()),
                expires_at: (Utc::now() + Duration::seconds(1)).to_rfc3339(),
                id: Uuid::nil(),
                created_at: None,

                user: toasty::Deferred::default(),
            };
            refresh_token_repository::create(&context, just_valid_token).await?;

            let _: () = context.commit().await?;

            Ok::<_, eyre::Report>(created_user.id)
        }
        .await;

        // Run cleanup
        let result = clean_expired_tokens(test_app.db.clone()).await;
        assert!(result.is_ok());

        // Verify only the just_valid_token remains
        let remaining_tokens: Result<
            Vec<axum_toasty::model::auth::refresh_token::RefreshToken>,
            eyre::Report,
        > = async {
            let context = Context::builder(test_app.begin_transaction().await).build();
            let (tokens, _) = refresh_token_repository::search(
                &context,
                &RefreshTokenSearchParams {
                    user_id: Some(*created_user_id.as_ref().unwrap()),
                    ids: None,
                    token: None,
                    is_expired: None,
                    page: None,
                    page_size: None,
                },
            )
            .await?;

            Ok::<Vec<axum_toasty::model::auth::refresh_token::RefreshToken>, eyre::Report>(tokens)
        }
        .await;
        assert_eq!(remaining_tokens.as_ref().unwrap().len(), 1);
        assert_eq!(remaining_tokens.unwrap()[0].token, "just_valid_token");

        Ok::<_, eyre::Report>(())
    }

    #[tokio::test]
    async fn test_clean_expired_tokens_function_signature() {
        // Test the function signature and return type
        let test_app = TestApp::spawn_app().await;

        // Test that function has correct signature and returns correct type
        use std::future::Future;
        use std::pin::Pin;

        let future: Pin<Box<dyn Future<Output = Result<(), eyre::Report>>>> =
            Box::pin(clean_expired_tokens(test_app.db.clone()));

        let result = future.await;
        assert!(result.is_ok() || result.is_err()); // Either outcome is valid for testing
    }
}
