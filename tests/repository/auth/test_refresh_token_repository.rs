use crate::setup::app::TestApp;
use uuid::Uuid;

use axum_toasty::core::context::Context;
use axum_toasty::repository::{
    auth::refresh_token_repository::{self, RefreshTokenSearchParams},
    user_repository,
};
use chrono::{Duration, Utc};

#[tokio::test]
async fn test_create_refresh_token() -> Result<(), eyre::Report> {
    let test_app = TestApp::spawn_app().await;
    let context = Context::builder(test_app.begin_transaction().await).build();

    // Create a user first
    let user_model = axum_toasty::model::user::User {
        email_verified_at: None,
        google_linked_at: None,
        disabled_at: None,
        storage_quota_bytes: None,
        avatar: None,
        email: "refresh_test@example.com".to_string(),
        password: "password123@".to_string(),
        first_name: Some("Refresh".to_string()),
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

    // Create refresh token
    let expires_at = (Utc::now() + Duration::hours(24)).to_rfc3339();
    let refresh_token_model = axum_toasty::model::auth::refresh_token::RefreshToken {
        user_id: created_user.id,
        token: "test_refresh_token_12345".to_string(),
        session_id: None,
        device_info: Some("Test Device".to_string()),
        ip_address: Some("192.168.1.1".to_string()),
        expires_at,
        created_at: Some(chrono::Utc::now().to_rfc3339()),
        id: Uuid::nil(),

        user: toasty::Deferred::default(),
    };

    let created_token = refresh_token_repository::create(&context, refresh_token_model).await?;

    assert!(!created_token.id.is_nil());
    assert_eq!(created_token.user_id, created_user.id);
    assert_eq!(created_token.token, "test_refresh_token_12345");
    assert_eq!(created_token.device_info, Some("Test Device".to_string()));
    assert_eq!(created_token.ip_address, Some("192.168.1.1".to_string()));

    Ok::<_, eyre::Report>(())
}

#[tokio::test]
async fn test_find_by_token_success() -> Result<(), eyre::Report> {
    let test_app = TestApp::spawn_app().await;
    let context = Context::builder(test_app.begin_transaction().await).build();

    // Create user and refresh token
    let user_model = axum_toasty::model::user::User {
        email_verified_at: None,
        google_linked_at: None,
        disabled_at: None,
        storage_quota_bytes: None,
        avatar: None,
        email: "find_token@example.com".to_string(),
        password: "password123@".to_string(),
        first_name: Some("Find".to_string()),
        last_name: Some("Token".to_string()),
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

    let token_value = "find_token_test_12345";
    let refresh_token_model = axum_toasty::model::auth::refresh_token::RefreshToken {
        user_id: created_user.id,
        token: token_value.to_string(),
        session_id: None,
        device_info: Some("Test Device".to_string()),
        ip_address: Some("192.168.1.1".to_string()),
        expires_at: (Utc::now() + Duration::hours(24)).to_rfc3339(),
        created_at: Some(chrono::Utc::now().to_rfc3339()),
        id: Uuid::nil(),

        user: toasty::Deferred::default(),
    };
    refresh_token_repository::create(&context, refresh_token_model).await?;

    // Test find_by_token
    let result = refresh_token_repository::find_by_token(&context, token_value).await?;

    assert!(result.is_some());
    let found_token = result.unwrap();
    assert_eq!(found_token.token, token_value);
    assert_eq!(found_token.user_id, created_user.id);

    Ok::<_, eyre::Report>(())
}

#[tokio::test]
async fn test_find_by_token_not_found() -> Result<(), eyre::Report> {
    let test_app = TestApp::spawn_app().await;
    let context = Context::builder(test_app.begin_transaction().await).build();

    let result = refresh_token_repository::find_by_token(&context, "nonexistent_token").await?;
    assert!(result.is_none());

    Ok::<_, eyre::Report>(())
}

#[tokio::test]
async fn test_find_by_user_and_token_success() -> Result<(), eyre::Report> {
    let test_app = TestApp::spawn_app().await;
    let context = Context::builder(test_app.begin_transaction().await).build();

    // Create user and refresh token
    let user_model = axum_toasty::model::user::User {
        email_verified_at: None,
        google_linked_at: None,
        disabled_at: None,
        storage_quota_bytes: None,
        avatar: None,
        email: "user_token@example.com".to_string(),
        password: "password123@".to_string(),
        first_name: Some("User".to_string()),
        last_name: Some("Token".to_string()),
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

    let token_value = "user_token_test_12345";
    let refresh_token_model = axum_toasty::model::auth::refresh_token::RefreshToken {
        user_id: created_user.id,
        token: token_value.to_string(),
        session_id: None,
        device_info: Some("Test Device".to_string()),
        ip_address: Some("192.168.1.1".to_string()),
        expires_at: (Utc::now() + Duration::hours(24)).to_rfc3339(),
        created_at: Some(chrono::Utc::now().to_rfc3339()),
        id: Uuid::nil(),

        user: toasty::Deferred::default(),
    };
    refresh_token_repository::create(&context, refresh_token_model).await?;

    // Test find_by_user_and_token
    let result =
        refresh_token_repository::find_by_user_and_token(&context, created_user.id, token_value)
            .await?;

    assert!(result.is_some());
    let found_token = result.unwrap();
    assert_eq!(found_token.token, token_value);
    assert_eq!(found_token.user_id, created_user.id);

    Ok::<_, eyre::Report>(())
}

#[tokio::test]
async fn test_find_by_user_and_token_expired() -> Result<(), eyre::Report> {
    let test_app = TestApp::spawn_app().await;
    let context = Context::builder(test_app.begin_transaction().await).build();

    // Create user and expired refresh token
    let user_model = axum_toasty::model::user::User {
        email_verified_at: None,
        google_linked_at: None,
        disabled_at: None,
        storage_quota_bytes: None,
        avatar: None,
        email: "expired_token@example.com".to_string(),
        password: "password123@".to_string(),
        first_name: Some("Expired".to_string()),
        last_name: Some("Token".to_string()),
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

    let token_value = "expired_token_test_12345";
    let refresh_token_model = axum_toasty::model::auth::refresh_token::RefreshToken {
        user_id: created_user.id,
        token: token_value.to_string(),
        session_id: None,
        device_info: Some("Test Device".to_string()),
        ip_address: Some("192.168.1.1".to_string()),
        expires_at: (Utc::now() - Duration::hours(1)).to_rfc3339(), // Expired 1 hour ago
        created_at: Some(chrono::Utc::now().to_rfc3339()),
        id: Uuid::nil(),

        user: toasty::Deferred::default(),
    };
    refresh_token_repository::create(&context, refresh_token_model).await?;

    // Test find_by_user_and_token with expired token
    let result =
        refresh_token_repository::find_by_user_and_token(&context, created_user.id, token_value)
            .await?;

    // Should return None because token is expired
    assert!(result.is_none());

    Ok::<_, eyre::Report>(())
}

#[tokio::test]
async fn test_search_by_user_id() -> Result<(), eyre::Report> {
    let test_app = TestApp::spawn_app().await;
    let context = Context::builder(test_app.begin_transaction().await).build();

    // Create user and multiple refresh tokens
    let user_model = axum_toasty::model::user::User {
        email_verified_at: None,
        google_linked_at: None,
        disabled_at: None,
        storage_quota_bytes: None,
        avatar: None,
        email: "search_tokens@example.com".to_string(),
        password: "password123@".to_string(),
        first_name: Some("Search".to_string()),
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

    // Create multiple tokens for the user
    for i in 1..=3 {
        let refresh_token_model = axum_toasty::model::auth::refresh_token::RefreshToken {
            user_id: created_user.id,
            token: format!("search_token_{}", i),
            session_id: None,
            device_info: Some(format!("Device {}", i)),
            ip_address: Some("192.168.1.1".to_string()),
            expires_at: (Utc::now() + Duration::hours(24)).to_rfc3339(),
            created_at: Some(chrono::Utc::now().to_rfc3339()),
            id: Uuid::nil(),

            user: toasty::Deferred::default(),
        };
        refresh_token_repository::create(&context, refresh_token_model).await?;
    }

    // Search by user_id
    let params = RefreshTokenSearchParams {
        user_id: Some(created_user.id),
        ids: None,
        token: None,
        is_expired: None,
        page: None,
        page_size: None,
    };
    let (results, total_count) = refresh_token_repository::search(&context, &params).await?;

    assert_eq!(results.len(), 3);
    assert_eq!(total_count, 3);
    for token in &results {
        assert_eq!(token.user_id, created_user.id);
    }

    Ok::<_, eyre::Report>(())
}

#[tokio::test]
async fn test_search_expired_tokens() -> Result<(), eyre::Report> {
    let test_app = TestApp::spawn_app().await;
    let context = Context::builder(test_app.begin_transaction().await).build();

    // Create user
    let user_model = axum_toasty::model::user::User {
        email_verified_at: None,
        google_linked_at: None,
        disabled_at: None,
        storage_quota_bytes: None,
        avatar: None,
        email: "expired_search@example.com".to_string(),
        password: "password123@".to_string(),
        first_name: Some("Expired".to_string()),
        last_name: Some("Search".to_string()),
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

    // Create expired tokens
    for i in 1..=2 {
        let refresh_token_model = axum_toasty::model::auth::refresh_token::RefreshToken {
            user_id: created_user.id,
            token: format!("expired_search_token_{}", i),
            session_id: None,
            device_info: Some(format!("Device {}", i)),
            ip_address: Some("192.168.1.1".to_string()),
            expires_at: (Utc::now() - Duration::hours(i as i64)).to_rfc3339(), // Expired,
            id: Uuid::nil(),
            created_at: None,

            user: toasty::Deferred::default(),
        };
        refresh_token_repository::create(&context, refresh_token_model).await?;
    }

    // Create valid token
    let valid_token_model = axum_toasty::model::auth::refresh_token::RefreshToken {
        user_id: created_user.id,
        token: "valid_search_token".to_string(),
        session_id: None,
        device_info: Some("Valid Device".to_string()),
        ip_address: Some("192.168.1.1".to_string()),
        expires_at: (Utc::now() + Duration::hours(24)).to_rfc3339(), // Valid,
        id: Uuid::nil(),
        created_at: None,

        user: toasty::Deferred::default(),
    };
    refresh_token_repository::create(&context, valid_token_model).await?;

    // Search for expired tokens
    let params = RefreshTokenSearchParams {
        user_id: Some(created_user.id),
        is_expired: Some(true),
        ids: None,
        token: None,
        page: None,
        page_size: None,
    };
    let (expired_results, expired_total_count) =
        refresh_token_repository::search(&context, &params).await?;
    assert_eq!(expired_results.len(), 2);
    assert_eq!(expired_total_count, 2);

    // Search for valid tokens
    let params = RefreshTokenSearchParams {
        user_id: Some(created_user.id),
        is_expired: Some(false),
        ids: None,
        token: None,
        page: None,
        page_size: None,
    };
    let (valid_results, valid_total_count) =
        refresh_token_repository::search(&context, &params).await?;
    assert_eq!(valid_results.len(), 1);
    assert_eq!(valid_total_count, 1);

    Ok::<_, eyre::Report>(())
}

#[tokio::test]
async fn test_delete_by_token() -> Result<(), eyre::Report> {
    let test_app = TestApp::spawn_app().await;
    let context = Context::builder(test_app.begin_transaction().await).build();

    // Create user and refresh token
    let user_model = axum_toasty::model::user::User {
        email_verified_at: None,
        google_linked_at: None,
        disabled_at: None,
        storage_quota_bytes: None,
        avatar: None,
        email: "delete_token@example.com".to_string(),
        password: "password123@".to_string(),
        first_name: Some("Delete".to_string()),
        last_name: Some("Token".to_string()),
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

    let token_value = "delete_token_test_12345";
    let refresh_token_model = axum_toasty::model::auth::refresh_token::RefreshToken {
        user_id: created_user.id,
        token: token_value.to_string(),
        session_id: None,
        device_info: Some("Test Device".to_string()),
        ip_address: Some("192.168.1.1".to_string()),
        expires_at: (Utc::now() + Duration::hours(24)).to_rfc3339(),
        id: Uuid::nil(),
        created_at: None,

        user: toasty::Deferred::default(),
    };
    refresh_token_repository::create(&context, refresh_token_model).await?;

    // Verify token exists
    let before_delete = refresh_token_repository::find_by_token(&context, token_value).await?;
    assert!(before_delete.is_some());

    // Delete token
    refresh_token_repository::delete_by_token(&context, token_value).await?;

    // Verify token is deleted
    let after_delete = refresh_token_repository::find_by_token(&context, token_value).await?;
    assert!(after_delete.is_none());

    Ok::<_, eyre::Report>(())
}

#[tokio::test]
async fn test_delete_by_tokens_batch() -> Result<(), eyre::Report> {
    let test_app = TestApp::spawn_app().await;
    let context = Context::builder(test_app.begin_transaction().await).build();

    // Create user and multiple refresh tokens
    let user_model = axum_toasty::model::user::User {
        email_verified_at: None,
        google_linked_at: None,
        disabled_at: None,
        storage_quota_bytes: None,
        avatar: None,
        email: "batch_delete@example.com".to_string(),
        password: "password123@".to_string(),
        first_name: Some("Batch".to_string()),
        last_name: Some("Delete".to_string()),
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

    let mut token_values = Vec::new();
    for i in 1..=5 {
        let token_value = format!("batch_delete_token_{}", i);
        token_values.push(token_value.clone());

        let refresh_token_model = axum_toasty::model::auth::refresh_token::RefreshToken {
            user_id: created_user.id,
            token: token_value,
            session_id: None,
            device_info: Some(format!("Device {}", i)),
            ip_address: Some("192.168.1.1".to_string()),
            expires_at: (Utc::now() + Duration::hours(24)).to_rfc3339(),
            id: Uuid::nil(),
            created_at: None,

            user: toasty::Deferred::default(),
        };
        refresh_token_repository::create(&context, refresh_token_model).await?;
    }

    // Verify all tokens exist
    let params = RefreshTokenSearchParams {
        user_id: Some(created_user.id),
        ids: None,
        token: None,
        is_expired: None,
        page: None,
        page_size: None,
    };
    let (before_delete, before_delete_total_count) =
        refresh_token_repository::search(&context, &params).await?;
    assert_eq!(before_delete.len(), 5);
    assert_eq!(before_delete_total_count, 5);

    // Delete tokens in batch
    refresh_token_repository::delete_by_tokens(&context, &token_values).await?;

    // Verify all tokens are deleted
    let (after_delete, after_delete_total_count) =
        refresh_token_repository::search(&context, &params).await?;
    assert_eq!(after_delete.len(), 0);
    assert_eq!(after_delete_total_count, 0);

    Ok::<_, eyre::Report>(())
}

#[tokio::test]
async fn test_search_with_pagination() -> Result<(), eyre::Report> {
    let test_app = TestApp::spawn_app().await;
    let context = Context::builder(test_app.begin_transaction().await).build();

    // Create user and multiple refresh tokens
    let user_model = axum_toasty::model::user::User {
        email_verified_at: None,
        google_linked_at: None,
        disabled_at: None,
        storage_quota_bytes: None,
        avatar: None,
        email: "pagination_test@example.com".to_string(),
        password: "password123@".to_string(),
        first_name: Some("Pagination".to_string()),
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

    // Create 10 tokens
    for i in 1..=10 {
        let refresh_token_model = axum_toasty::model::auth::refresh_token::RefreshToken {
            user_id: created_user.id,
            token: format!("pagination_token_{:02}", i),
            session_id: None,
            device_info: Some(format!("Device {}", i)),
            ip_address: Some("192.168.1.1".to_string()),
            expires_at: (Utc::now() + Duration::hours(24)).to_rfc3339(),
            id: Uuid::nil(),
            created_at: None,

            user: toasty::Deferred::default(),
        };
        refresh_token_repository::create(&context, refresh_token_model).await?;
    }

    // Test pagination - first page
    let params = RefreshTokenSearchParams {
        user_id: Some(created_user.id),
        page: Some(1),
        page_size: Some(5),
        ids: None,
        token: None,
        is_expired: None,
    };
    let (page1, page1_total_count) = refresh_token_repository::search(&context, &params).await?;
    assert_eq!(page1.len(), 5);
    assert_eq!(page1_total_count, 10);

    // Test pagination - second page
    let params = RefreshTokenSearchParams {
        user_id: Some(created_user.id),
        page: Some(2),
        page_size: Some(5),
        ids: None,
        token: None,
        is_expired: None,
    };
    let (page2, page2_total_count) = refresh_token_repository::search(&context, &params).await?;
    assert_eq!(page2.len(), 5);
    assert_eq!(page2_total_count, 10);

    // Verify different results
    let page1_tokens: Vec<String> = page1.iter().map(|t| t.token.clone()).collect();
    let page2_tokens: Vec<String> = page2.iter().map(|t| t.token.clone()).collect();

    // Pages should have different tokens
    for token in &page1_tokens {
        assert!(!page2_tokens.contains(token));
    }

    Ok::<_, eyre::Report>(())
}

#[tokio::test]
async fn test_expire_by_only_moves_expiry_earlier() -> Result<(), eyre::Report> {
    let test_app = TestApp::spawn_app().await;
    let context = Context::builder(test_app.begin_transaction().await).build();
    let user = user_repository::create(
        &context,
        axum_toasty::model::user::User {
            email: "expire_by@example.com".to_string(),
            role: "user".to_string(),
            ..Default::default()
        },
    )
    .await?;
    let token = refresh_token_repository::create(
        &context,
        axum_toasty::model::auth::refresh_token::RefreshToken {
            user_id: user.id,
            token: "expire_by_token".to_string(),
            session_id: None,
            expires_at: (Utc::now() + Duration::hours(24)).to_rfc3339(),
            ..Default::default()
        },
    )
    .await?;

    let soon = (Utc::now() + Duration::seconds(30)).to_rfc3339();
    refresh_token_repository::expire_by(&context, token, &soon).await?;
    let token = refresh_token_repository::find_by_token(&context, "expire_by_token")
        .await?
        .unwrap();
    assert_eq!(token.expires_at, soon);

    let later = (Utc::now() + Duration::hours(1)).to_rfc3339();
    refresh_token_repository::expire_by(&context, token, &later).await?;
    let token = refresh_token_repository::find_by_token(&context, "expire_by_token")
        .await?
        .unwrap();
    assert_eq!(token.expires_at, soon);

    Ok(())
}
