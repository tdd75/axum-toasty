use axum_toasty::core::{context::Context, db::ordering::SortOrder};
use axum_toasty::repository::user_repository::{self, UserOrderByField, UserSearchParams};

use crate::setup::app::TestApp;

#[tokio::test]
async fn test_find_by_id_success() -> Result<(), eyre::Report> {
    let test_app = TestApp::spawn_app().await;
    let context = Context::builder(test_app.begin_transaction().await).build();

    // Create a user
    let user_model = axum_toasty::model::user::User {
        email_verified_at: None,
        google_linked_at: None,
        disabled_at: None,
        storage_quota_bytes: None,
        avatar: None,
        email: "find_by_id@example.com".to_string(),
        password: "password123@".to_string(),
        first_name: Some("Find".to_string()),
        last_name: Some("ById".to_string()),
        display_name: None,
        phone: Some("+11234567890".to_string()),
        id: 0,
        created_at: None,
        updated_at: None,
        created_user_id: None,
        updated_user_id: None,
        role: "user".to_string(),
        password_reset_tokens: toasty::Deferred::default(),
        refresh_tokens: toasty::Deferred::default(),
    };

    let created_user = user_repository::create(&context, user_model).await?;

    // Test find_by_id
    let result = user_repository::find_by_id(&context, created_user.id).await?;

    assert!(result.is_some());
    let user = result.unwrap();
    assert_eq!(user.email, "find_by_id@example.com");

    Ok::<_, eyre::Report>(())
}

#[tokio::test]
async fn test_find_by_id_not_found() -> Result<(), eyre::Report> {
    let test_app = TestApp::spawn_app().await;
    let context = Context::builder(test_app.begin_transaction().await).build();

    // Test with non-existent ID
    let result = user_repository::find_by_id(&context, 999999).await?;

    assert!(result.is_none());

    Ok::<_, eyre::Report>(())
}

#[tokio::test]
async fn test_find_by_email_success() -> Result<(), eyre::Report> {
    let test_app = TestApp::spawn_app().await;
    let context = Context::builder(test_app.begin_transaction().await).build();

    // Create a user
    let user_model = axum_toasty::model::user::User {
        email_verified_at: None,
        google_linked_at: None,
        disabled_at: None,
        storage_quota_bytes: None,
        avatar: None,
        email: "find_by_email@example.com".to_string(),
        password: "password123@".to_string(),
        first_name: Some("Find".to_string()),
        last_name: Some("ByEmail".to_string()),
        display_name: None,
        phone: Some("+11234567890".to_string()),
        id: 0,
        created_at: None,
        updated_at: None,
        created_user_id: None,
        updated_user_id: None,
        role: "user".to_string(),
        password_reset_tokens: toasty::Deferred::default(),
        refresh_tokens: toasty::Deferred::default(),
    };

    user_repository::create(&context, user_model).await?;

    // Test find_by_email
    let result = user_repository::find_by_email(&context, "find_by_email@example.com").await?;

    assert!(result.is_some());
    let user = result.unwrap();
    assert_eq!(user.email, "find_by_email@example.com");

    Ok::<_, eyre::Report>(())
}

#[tokio::test]
async fn test_find_by_email_not_found() -> Result<(), eyre::Report> {
    let test_app = TestApp::spawn_app().await;
    let context = Context::builder(test_app.begin_transaction().await).build();

    // Test with non-existent email
    let result = user_repository::find_by_email(&context, "nonexistent@example.com").await?;

    assert!(result.is_none());

    Ok::<_, eyre::Report>(())
}

#[tokio::test]
async fn test_create_user() -> Result<(), eyre::Report> {
    let test_app = TestApp::spawn_app().await;
    let context = Context::builder(test_app.begin_transaction().await).build();

    let user_model = axum_toasty::model::user::User {
        email_verified_at: None,
        google_linked_at: None,
        disabled_at: None,
        storage_quota_bytes: None,
        avatar: None,
        email: "create_user@example.com".to_string(),
        password: "password123@".to_string(),
        first_name: Some("Create".to_string()),
        last_name: Some("User".to_string()),
        display_name: None,
        phone: Some("+11234567890".to_string()),
        id: 0,
        created_at: None,
        updated_at: None,
        created_user_id: None,
        updated_user_id: None,
        role: "user".to_string(),
        password_reset_tokens: toasty::Deferred::default(),
        refresh_tokens: toasty::Deferred::default(),
    };

    let created_user = user_repository::create(&context, user_model).await?;

    assert!(created_user.id > 0);
    assert_eq!(created_user.email, "create_user@example.com");
    assert!(created_user.created_at.is_some());
    assert!(created_user.updated_at.is_some());

    Ok::<_, eyre::Report>(())
}

#[tokio::test]
async fn test_delete_user() -> Result<(), eyre::Report> {
    let test_app = TestApp::spawn_app().await;
    let context = Context::builder(test_app.begin_transaction().await).build();

    // Create a user
    let user_model = axum_toasty::model::user::User {
        email_verified_at: None,
        google_linked_at: None,
        disabled_at: None,
        storage_quota_bytes: None,
        avatar: None,
        email: "delete_user@example.com".to_string(),
        password: "password123@".to_string(),
        first_name: Some("Delete".to_string()),
        last_name: Some("User".to_string()),
        display_name: None,
        phone: Some("+11234567890".to_string()),
        id: 0,
        created_at: None,
        updated_at: None,
        created_user_id: None,
        updated_user_id: None,
        role: "user".to_string(),
        password_reset_tokens: toasty::Deferred::default(),
        refresh_tokens: toasty::Deferred::default(),
    };

    let created_user = user_repository::create(&context, user_model).await?;

    // Delete the user
    let active_model: axum_toasty::model::user::User = created_user.clone();
    user_repository::delete(&context, active_model).await?;

    // Verify deletion
    let result = user_repository::find_by_id(&context, created_user.id).await?;
    assert!(result.is_none());

    Ok::<_, eyre::Report>(())
}

#[tokio::test]
async fn test_search_no_filters() -> Result<(), eyre::Report> {
    let test_app = TestApp::spawn_app().await;
    let context = Context::builder(test_app.begin_transaction().await).build();

    // Create multiple users
    let users = vec![
        axum_toasty::model::user::User {
            email_verified_at: None,
            google_linked_at: None,
            disabled_at: None,
            storage_quota_bytes: None,
            avatar: None,
            email: "search1@example.com".to_string(),
            password: "password123@".to_string(),
            first_name: Some("Alice".to_string()),
            last_name: Some("Johnson".to_string()),
            display_name: None,
            phone: Some("+11234567890".to_string()),
            id: 0,
            created_at: None,
            updated_at: None,
            created_user_id: None,
            updated_user_id: None,
            role: "user".to_string(),
            password_reset_tokens: toasty::Deferred::default(),
            refresh_tokens: toasty::Deferred::default(),
        },
        axum_toasty::model::user::User {
            email_verified_at: None,
            google_linked_at: None,
            disabled_at: None,
            storage_quota_bytes: None,
            avatar: None,
            email: "search2@example.com".to_string(),
            password: "password123@".to_string(),
            first_name: Some("Bob".to_string()),
            last_name: Some("Smith".to_string()),
            display_name: None,
            phone: Some("+11234567891".to_string()),
            id: 0,
            created_at: None,
            updated_at: None,
            created_user_id: None,
            updated_user_id: None,
            role: "user".to_string(),
            password_reset_tokens: toasty::Deferred::default(),
            refresh_tokens: toasty::Deferred::default(),
        },
        axum_toasty::model::user::User {
            email_verified_at: None,
            google_linked_at: None,
            disabled_at: None,
            storage_quota_bytes: None,
            avatar: None,
            email: "search3@example.com".to_string(),
            password: "password123@".to_string(),
            first_name: Some("Charlie".to_string()),
            last_name: Some("Brown".to_string()),
            display_name: None,
            phone: Some("+11234567892".to_string()),
            id: 0,
            created_at: None,
            updated_at: None,
            created_user_id: None,
            updated_user_id: None,
            role: "user".to_string(),
            password_reset_tokens: toasty::Deferred::default(),
            refresh_tokens: toasty::Deferred::default(),
        },
    ];

    for user in users {
        user_repository::create(&context, user).await?;
    }

    // Search without filters (should return all users with default pagination)
    let (result, _total_count) = user_repository::search(
        &context,
        &UserSearchParams {
            pinned_id: None,
            role: None,
            ids: None,
            email: None,
            first_name: None,
            last_name: None,
            order_by: vec![],

            page: None,
            page_size: None,
        },
    )
    .await?;

    assert!(result.len() >= 3); // Should contain at least the 3 users we created

    Ok::<_, eyre::Report>(())
}

#[tokio::test]
async fn test_search_by_email() -> Result<(), eyre::Report> {
    let test_app = TestApp::spawn_app().await;
    let context = Context::builder(test_app.begin_transaction().await).build();

    // Create users with specific emails
    let users = vec![
        axum_toasty::model::user::User {
            email_verified_at: None,
            google_linked_at: None,
            disabled_at: None,
            storage_quota_bytes: None,
            avatar: None,
            email: "email_filter_test1@example.com".to_string(),
            password: "password123@".to_string(),
            first_name: Some("Alice".to_string()),
            last_name: Some("Johnson".to_string()),
            display_name: None,
            id: 0,
            created_at: None,
            updated_at: None,
            created_user_id: None,
            updated_user_id: None,
            role: "user".to_string(),
            password_reset_tokens: toasty::Deferred::default(),
            refresh_tokens: toasty::Deferred::default(),
            phone: None,
        },
        axum_toasty::model::user::User {
            email_verified_at: None,
            google_linked_at: None,
            disabled_at: None,
            storage_quota_bytes: None,
            avatar: None,
            email: "email_filter_test2@example.com".to_string(),
            password: "password123@".to_string(),
            first_name: Some("Bob".to_string()),
            last_name: Some("Smith".to_string()),
            display_name: None,
            id: 0,
            created_at: None,
            updated_at: None,
            created_user_id: None,
            updated_user_id: None,
            role: "user".to_string(),
            password_reset_tokens: toasty::Deferred::default(),
            refresh_tokens: toasty::Deferred::default(),
            phone: None,
        },
        axum_toasty::model::user::User {
            email_verified_at: None,
            google_linked_at: None,
            disabled_at: None,
            storage_quota_bytes: None,
            avatar: None,
            email: "other@example.com".to_string(),
            password: "password123@".to_string(),
            first_name: Some("Charlie".to_string()),
            last_name: Some("Brown".to_string()),
            display_name: None,
            id: 0,
            created_at: None,
            updated_at: None,
            created_user_id: None,
            updated_user_id: None,
            role: "user".to_string(),
            password_reset_tokens: toasty::Deferred::default(),
            refresh_tokens: toasty::Deferred::default(),
            phone: None,
        },
    ];

    for user in users {
        user_repository::create(&context, user).await?;
    }

    // Search by email containing "email_filter_test"
    let (result, _total_count) = user_repository::search(
        &context,
        &UserSearchParams {
            pinned_id: None,
            role: None,
            email: Some("email_filter_test"),
            ids: None,
            first_name: None,
            last_name: None,
            order_by: vec![],

            page: None,
            page_size: None,
        },
    )
    .await?;

    assert_eq!(result.len(), 2);
    assert!(result.iter().all(|u| u.email.contains("email_filter_test")));

    Ok::<_, eyre::Report>(())
}

#[tokio::test]
async fn test_search_by_first_name() -> Result<(), eyre::Report> {
    let test_app = TestApp::spawn_app().await;
    let context = Context::builder(test_app.begin_transaction().await).build();

    // Create users with specific first names
    let users = vec![
        axum_toasty::model::user::User {
            email_verified_at: None,
            google_linked_at: None,
            disabled_at: None,
            storage_quota_bytes: None,
            avatar: None,
            email: "first_name_test1@example.com".to_string(),
            password: "password123@".to_string(),
            first_name: Some("Alexander".to_string()),
            last_name: Some("Johnson".to_string()),
            display_name: None,
            id: 0,
            created_at: None,
            updated_at: None,
            created_user_id: None,
            updated_user_id: None,
            role: "user".to_string(),
            password_reset_tokens: toasty::Deferred::default(),
            refresh_tokens: toasty::Deferred::default(),
            phone: None,
        },
        axum_toasty::model::user::User {
            email_verified_at: None,
            google_linked_at: None,
            disabled_at: None,
            storage_quota_bytes: None,
            avatar: None,
            email: "first_name_test2@example.com".to_string(),
            password: "password123@".to_string(),
            first_name: Some("Alexandra".to_string()),
            last_name: Some("Smith".to_string()),
            display_name: None,
            id: 0,
            created_at: None,
            updated_at: None,
            created_user_id: None,
            updated_user_id: None,
            role: "user".to_string(),
            password_reset_tokens: toasty::Deferred::default(),
            refresh_tokens: toasty::Deferred::default(),
            phone: None,
        },
        axum_toasty::model::user::User {
            email_verified_at: None,
            google_linked_at: None,
            disabled_at: None,
            storage_quota_bytes: None,
            avatar: None,
            email: "first_name_test3@example.com".to_string(),
            password: "password123@".to_string(),
            first_name: Some("Bob".to_string()),
            last_name: Some("Brown".to_string()),
            display_name: None,
            id: 0,
            created_at: None,
            updated_at: None,
            created_user_id: None,
            updated_user_id: None,
            role: "user".to_string(),
            password_reset_tokens: toasty::Deferred::default(),
            refresh_tokens: toasty::Deferred::default(),
            phone: None,
        },
    ];

    for user in users {
        user_repository::create(&context, user).await?;
    }

    // Search by first name containing "Alex"
    let (result, _total_count) = user_repository::search(
        &context,
        &UserSearchParams {
            pinned_id: None,
            role: None,
            first_name: Some("Alex"),
            ids: None,
            email: None,
            last_name: None,
            order_by: vec![],

            page: None,
            page_size: None,
        },
    )
    .await?;

    assert_eq!(result.len(), 2);
    assert!(
        result
            .iter()
            .all(|u| u.first_name.as_ref().unwrap().contains("Alex"))
    );

    Ok::<_, eyre::Report>(())
}

#[tokio::test]
async fn test_search_by_last_name() -> Result<(), eyre::Report> {
    let test_app = TestApp::spawn_app().await;
    let context = Context::builder(test_app.begin_transaction().await).build();

    // Create users with specific last names
    let users = vec![
        axum_toasty::model::user::User {
            email_verified_at: None,
            google_linked_at: None,
            disabled_at: None,
            storage_quota_bytes: None,
            avatar: None,
            email: "last_name_test1@example.com".to_string(),
            password: "password123@".to_string(),
            first_name: Some("Alice".to_string()),
            last_name: Some("Johnson".to_string()),
            display_name: None,
            id: 0,
            created_at: None,
            updated_at: None,
            created_user_id: None,
            updated_user_id: None,
            role: "user".to_string(),
            password_reset_tokens: toasty::Deferred::default(),
            refresh_tokens: toasty::Deferred::default(),
            phone: None,
        },
        axum_toasty::model::user::User {
            email_verified_at: None,
            google_linked_at: None,
            disabled_at: None,
            storage_quota_bytes: None,
            avatar: None,
            email: "last_name_test2@example.com".to_string(),
            password: "password123@".to_string(),
            first_name: Some("Bob".to_string()),
            last_name: Some("Johnson".to_string()),
            display_name: None,
            id: 0,
            created_at: None,
            updated_at: None,
            created_user_id: None,
            updated_user_id: None,
            role: "user".to_string(),
            password_reset_tokens: toasty::Deferred::default(),
            refresh_tokens: toasty::Deferred::default(),
            phone: None,
        },
        axum_toasty::model::user::User {
            email_verified_at: None,
            google_linked_at: None,
            disabled_at: None,
            storage_quota_bytes: None,
            avatar: None,
            email: "last_name_test3@example.com".to_string(),
            password: "password123@".to_string(),
            first_name: Some("Charlie".to_string()),
            last_name: Some("Smith".to_string()),
            display_name: None,
            id: 0,
            created_at: None,
            updated_at: None,
            created_user_id: None,
            updated_user_id: None,
            role: "user".to_string(),
            password_reset_tokens: toasty::Deferred::default(),
            refresh_tokens: toasty::Deferred::default(),
            phone: None,
        },
    ];

    for user in users {
        user_repository::create(&context, user).await?;
    }

    // Search by last name "Johnson"
    let (result, _total_count) = user_repository::search(
        &context,
        &UserSearchParams {
            pinned_id: None,
            role: None,
            last_name: Some("Johnson"),
            ids: None,
            email: None,
            first_name: None,
            order_by: vec![],

            page: None,
            page_size: None,
        },
    )
    .await?;

    assert_eq!(result.len(), 2);
    assert!(
        result
            .iter()
            .all(|u| u.last_name.as_ref().unwrap().contains("Johnson"))
    );

    Ok::<_, eyre::Report>(())
}

#[tokio::test]
async fn test_search_with_multiple_filters() -> Result<(), eyre::Report> {
    let test_app = TestApp::spawn_app().await;
    let context = Context::builder(test_app.begin_transaction().await).build();

    // Create users for complex filtering
    let users = vec![
        axum_toasty::model::user::User {
            email_verified_at: None,
            google_linked_at: None,
            disabled_at: None,
            storage_quota_bytes: None,
            avatar: None,
            email: "multi_filter_alice@test.com".to_string(),
            password: "password123@".to_string(),
            first_name: Some("Alice".to_string()),
            last_name: Some("Johnson".to_string()),
            display_name: None,
            id: 0,
            created_at: None,
            updated_at: None,
            created_user_id: None,
            updated_user_id: None,
            role: "user".to_string(),
            password_reset_tokens: toasty::Deferred::default(),
            refresh_tokens: toasty::Deferred::default(),
            phone: None,
        },
        axum_toasty::model::user::User {
            email_verified_at: None,
            google_linked_at: None,
            disabled_at: None,
            storage_quota_bytes: None,
            avatar: None,
            email: "multi_filter_bob@test.com".to_string(),
            password: "password123@".to_string(),
            first_name: Some("Alice".to_string()),
            last_name: Some("Smith".to_string()),
            display_name: None,
            id: 0,
            created_at: None,
            updated_at: None,
            created_user_id: None,
            updated_user_id: None,
            role: "user".to_string(),
            password_reset_tokens: toasty::Deferred::default(),
            refresh_tokens: toasty::Deferred::default(),
            phone: None,
        },
        axum_toasty::model::user::User {
            email_verified_at: None,
            google_linked_at: None,
            disabled_at: None,
            storage_quota_bytes: None,
            avatar: None,
            email: "other_domain@example.com".to_string(),
            password: "password123@".to_string(),
            first_name: Some("Alice".to_string()),
            last_name: Some("Johnson".to_string()),
            display_name: None,
            id: 0,
            created_at: None,
            updated_at: None,
            created_user_id: None,
            updated_user_id: None,
            role: "user".to_string(),
            password_reset_tokens: toasty::Deferred::default(),
            refresh_tokens: toasty::Deferred::default(),
            phone: None,
        },
    ];

    for user in users {
        user_repository::create(&context, user).await?;
    }

    // Search with multiple filters: email contains "test" AND first_name contains "Alice" AND last_name contains "Johnson"
    let (result, _total_count) = user_repository::search(
        &context,
        &UserSearchParams {
            pinned_id: None,
            role: None,
            email: Some("test"),
            first_name: Some("Alice"),
            last_name: Some("Johnson"),
            ids: None,
            order_by: vec![],

            page: None,
            page_size: None,
        },
    )
    .await?;

    assert_eq!(result.len(), 1);
    let user = &result[0];
    assert!(user.email.contains("test"));
    assert_eq!(user.first_name.as_ref().unwrap(), "Alice");
    assert_eq!(user.last_name.as_ref().unwrap(), "Johnson");

    Ok::<_, eyre::Report>(())
}

#[tokio::test]
async fn test_search_pagination() -> Result<(), eyre::Report> {
    let test_app = TestApp::spawn_app().await;
    let context = Context::builder(test_app.begin_transaction().await).build();

    // Create multiple users for pagination testing
    for i in 1..=15 {
        let user = axum_toasty::model::user::User {
            email_verified_at: None,
            google_linked_at: None,
            disabled_at: None,
            storage_quota_bytes: None,
            avatar: None,
            email: format!("pagination_test_{}@example.com", i),
            password: "password123@".to_string(),
            first_name: Some(format!("User{}", i)),
            last_name: Some("Test".to_string()),
            display_name: None,
            id: 0,
            created_at: None,
            updated_at: None,
            created_user_id: None,
            updated_user_id: None,
            role: "user".to_string(),
            password_reset_tokens: toasty::Deferred::default(),
            refresh_tokens: toasty::Deferred::default(),
            phone: None,
        };
        user_repository::create(&context, user).await?;
    }

    // Create ordering for consistent pagination

    // Test first page (page 1) with page size 5
    let (page1_result, page1_count) = user_repository::search(
        &context,
        &UserSearchParams {
            pinned_id: None,
            role: None,
            email: Some("pagination_test"),
            order_by: vec![],

            page: Some(1),
            page_size: Some(5),
            ids: None,
            first_name: None,
            last_name: None,
        },
    )
    .await?;

    assert_eq!(page1_result.len(), 5);
    assert_eq!(page1_count, 15);

    // Test second page (page 2) with page size 5
    let (page2_result, page2_count) = user_repository::search(
        &context,
        &UserSearchParams {
            pinned_id: None,
            role: None,
            email: Some("pagination_test"),
            order_by: vec![],

            page: Some(2),
            page_size: Some(5),
            ids: None,
            first_name: None,
            last_name: None,
        },
    )
    .await?;

    assert_eq!(page2_result.len(), 5);
    assert_eq!(page2_count, 15);

    // Test third page (page 3) with page size 5
    let (page3_result, page3_count) = user_repository::search(
        &context,
        &UserSearchParams {
            pinned_id: None,
            role: None,
            email: Some("pagination_test"),
            order_by: vec![],

            page: Some(3),
            page_size: Some(5),
            ids: None,
            first_name: None,
            last_name: None,
        },
    )
    .await?;

    assert_eq!(page3_result.len(), 5);
    assert_eq!(page3_count, 15);

    // Test fourth page (page 4) with page size 5 - should have no results or fewer
    let (page4_result, page4_count) = user_repository::search(
        &context,
        &UserSearchParams {
            pinned_id: None,
            role: None,
            email: Some("pagination_test"),
            order_by: vec![],

            page: Some(4),
            page_size: Some(5),
            ids: None,
            first_name: None,
            last_name: None,
        },
    )
    .await?;

    assert!(page4_result.len() <= 5);
    assert_eq!(page4_count, 15);

    // Ensure pages contain different users
    let page1_emails: std::collections::HashSet<_> =
        page1_result.iter().map(|u| &u.email).collect();
    let page2_emails: std::collections::HashSet<_> =
        page2_result.iter().map(|u| &u.email).collect();

    assert!(page1_emails.is_disjoint(&page2_emails));

    Ok::<_, eyre::Report>(())
}

#[tokio::test]
async fn test_search_order_by_before_pagination() -> Result<(), eyre::Report> {
    let test_app = TestApp::spawn_app().await;
    let context = Context::builder(test_app.begin_transaction().await).build();

    for email_suffix in ["delta", "bravo", "charlie", "alpha"] {
        let user = axum_toasty::model::user::User {
            email_verified_at: None,
            google_linked_at: None,
            disabled_at: None,
            storage_quota_bytes: None,
            avatar: None,
            email: format!("repo_order_page_{email_suffix}@example.com"),
            password: "password123@".to_string(),
            first_name: Some(email_suffix.to_string()),
            last_name: Some("OrderPage".to_string()),
            display_name: None,
            id: 0,
            created_at: None,
            updated_at: None,
            created_user_id: None,
            updated_user_id: None,
            role: "user".to_string(),
            password_reset_tokens: toasty::Deferred::default(),
            refresh_tokens: toasty::Deferred::default(),
            phone: None,
        };
        user_repository::create(&context, user).await?;
    }

    let (result, total_count) = user_repository::search(
        &context,
        &UserSearchParams {
            pinned_id: None,
            role: None,
            email: Some("repo_order_page_"),
            order_by: vec![(UserOrderByField::Email, SortOrder::Asc)],
            page: Some(1),
            page_size: Some(2),
            ids: None,
            first_name: None,
            last_name: None,
        },
    )
    .await?;

    let emails: Vec<&str> = result.iter().map(|user| user.email.as_str()).collect();

    assert_eq!(total_count, 4);
    assert_eq!(
        emails,
        vec![
            "repo_order_page_alpha@example.com",
            "repo_order_page_bravo@example.com",
        ]
    );

    Ok::<_, eyre::Report>(())
}

#[tokio::test]
async fn test_search_empty_result() -> Result<(), eyre::Report> {
    let test_app = TestApp::spawn_app().await;
    let context = Context::builder(test_app.begin_transaction().await).build();

    // Search for non-existent data
    let (result, _total_count) = user_repository::search(
        &context,
        &UserSearchParams {
            pinned_id: None,
            role: None,
            email: Some("nonexistent"),
            ids: None,
            first_name: None,
            last_name: None,
            order_by: vec![],

            page: None,
            page_size: None,
        },
    )
    .await?;

    assert_eq!(result.len(), 0);

    Ok::<_, eyre::Report>(())
}

#[tokio::test]
async fn test_update_user_all_fields() -> Result<(), eyre::Report> {
    let test_app = TestApp::spawn_app().await;
    let context = Context::builder(test_app.begin_transaction().await).build();

    // Create initial user
    let initial_user = axum_toasty::model::user::User {
        email_verified_at: None,
        google_linked_at: None,
        disabled_at: None,
        storage_quota_bytes: None,
        avatar: None,
        email: "update_test@example.com".to_string(),
        password: "old_password".to_string(),
        first_name: Some("Old".to_string()),
        last_name: Some("Name".to_string()),
        display_name: None,
        phone: Some("+11234567890".to_string()),
        id: 0,
        created_at: None,
        updated_at: None,
        created_user_id: None,
        updated_user_id: None,
        role: "user".to_string(),
        password_reset_tokens: toasty::Deferred::default(),
        refresh_tokens: toasty::Deferred::default(),
    };

    let created_user = user_repository::create(&context, initial_user).await?;
    let initial_updated_at = created_user.updated_at.clone();

    // Update all fields
    let mut user_active: axum_toasty::model::user::User = created_user.clone();
    user_active.email = "new_email@example.com".to_string();
    user_active.password = "new_password".to_string();
    user_active.first_name = Some("New".to_string());
    user_active.last_name = Some("Updated".to_string());
    user_active.phone = Some("+1987654321".to_string());

    let updated_user = user_repository::update(&context, user_active).await?;

    // Verify all fields were updated
    assert_eq!(updated_user.email, "new_email@example.com");
    assert_eq!(updated_user.password, "new_password");
    assert_eq!(updated_user.first_name.unwrap(), "New");
    assert_eq!(updated_user.last_name.unwrap(), "Updated");
    assert_eq!(updated_user.phone.unwrap(), "+1987654321");

    // Verify updated_at was changed
    assert_ne!(updated_user.updated_at, initial_updated_at);
    assert!(updated_user.updated_at > initial_updated_at);

    Ok::<_, eyre::Report>(())
}

#[tokio::test]
async fn test_update_user_partial_fields() -> Result<(), eyre::Report> {
    let test_app = TestApp::spawn_app().await;
    let context = Context::builder(test_app.begin_transaction().await).build();

    // Create initial user
    let initial_user = axum_toasty::model::user::User {
        email_verified_at: None,
        google_linked_at: None,
        disabled_at: None,
        storage_quota_bytes: None,
        avatar: None,
        email: "partial_update@example.com".to_string(),
        password: "original_password".to_string(),
        first_name: Some("Original".to_string()),
        last_name: Some("LastName".to_string()),
        display_name: None,
        phone: Some("+11112223333".to_string()),
        id: 0,
        created_at: None,
        updated_at: None,
        created_user_id: None,
        updated_user_id: None,
        role: "user".to_string(),
        password_reset_tokens: toasty::Deferred::default(),
        refresh_tokens: toasty::Deferred::default(),
    };

    let created_user = user_repository::create(&context, initial_user).await?;

    // Update only email and first_name
    let mut user_active: axum_toasty::model::user::User = created_user.clone();
    user_active.email = "updated_email@example.com".to_string();
    user_active.first_name = Some("Updated".to_string());

    let updated_user = user_repository::update(&context, user_active).await?;

    // Verify only specified fields were updated
    assert_eq!(updated_user.email, "updated_email@example.com");
    assert_eq!(updated_user.password, "original_password"); // unchanged
    assert_eq!(updated_user.first_name.unwrap(), "Updated");
    assert_eq!(updated_user.last_name.unwrap(), "LastName"); // unchanged
    assert_eq!(updated_user.phone.unwrap(), "+11112223333"); // unchanged
    assert_eq!(updated_user.updated_user_id, created_user.updated_user_id); // unchanged

    Ok::<_, eyre::Report>(())
}

#[tokio::test]
async fn test_update_user_not_found() -> Result<(), eyre::Report> {
    let test_app = TestApp::spawn_app().await;
    let context = Context::builder(test_app.begin_transaction().await).build();

    // Try to update non-existent user
    let user_active = axum_toasty::model::user::User {
        email_verified_at: None,
        google_linked_at: None,
        disabled_at: None,
        storage_quota_bytes: None,
        avatar: None,
        id: 999999, // non-existent ID
        email: "test@example.com".to_string(),
        created_at: None,
        updated_at: None,
        created_user_id: None,
        updated_user_id: None,
        role: "user".to_string(),
        password_reset_tokens: toasty::Deferred::default(),
        refresh_tokens: toasty::Deferred::default(),
        password: "dummy".to_string(),
        first_name: None,
        last_name: None,
        display_name: None,
        phone: None,
    };
    let result = user_repository::update(&context, user_active).await;

    // Should return an error when trying to update non-existent user
    assert!(result.is_err());

    Ok::<_, eyre::Report>(())
}

#[tokio::test]
async fn test_update_user_no_changes() -> Result<(), eyre::Report> {
    let test_app = TestApp::spawn_app().await;
    let context = Context::builder(test_app.begin_transaction().await).build();

    // Create initial user
    let initial_user = axum_toasty::model::user::User {
        email_verified_at: None,
        google_linked_at: None,
        disabled_at: None,
        storage_quota_bytes: None,
        avatar: None,
        email: "no_changes@example.com".to_string(),
        password: "password123@".to_string(),
        first_name: Some("NoChange".to_string()),
        last_name: Some("User".to_string()),
        display_name: None,
        phone: Some("+15551234567".to_string()),
        id: 0,
        created_at: None,
        updated_at: None,
        created_user_id: None,
        updated_user_id: None,
        role: "user".to_string(),
        password_reset_tokens: toasty::Deferred::default(),
        refresh_tokens: toasty::Deferred::default(),
    };

    let created_user = user_repository::create(&context, initial_user).await?;
    let initial_updated_at = created_user.updated_at.clone();

    // Update with no field changes (just convert existing user to ActiveModel)
    let user_active: axum_toasty::model::user::User = created_user.clone();
    let updated_user = user_repository::update(&context, user_active).await?;

    // Verify all original fields remain the same except updated_at
    assert_eq!(updated_user.email, created_user.email);
    assert_eq!(updated_user.password, created_user.password);
    assert_eq!(updated_user.first_name, created_user.first_name);
    assert_eq!(updated_user.last_name, created_user.last_name);
    assert_eq!(updated_user.phone, created_user.phone);
    assert_eq!(updated_user.updated_user_id, created_user.updated_user_id);

    // updated_at should still be updated even with no field changes
    assert!(updated_user.updated_at > initial_updated_at);

    Ok::<_, eyre::Report>(())
}

#[tokio::test]
async fn test_update_user_clear_optional_fields() -> Result<(), eyre::Report> {
    let test_app = TestApp::spawn_app().await;
    let context = Context::builder(test_app.begin_transaction().await).build();

    // Create initial user with optional fields
    let initial_user = axum_toasty::model::user::User {
        email_verified_at: None,
        google_linked_at: None,
        disabled_at: None,
        storage_quota_bytes: None,
        avatar: None,
        email: "clear_fields@example.com".to_string(),
        password: "password123@".to_string(),
        first_name: Some("Clear".to_string()),
        last_name: Some("Fields".to_string()),
        display_name: None,
        phone: Some("+19998887777".to_string()),
        id: 0,
        created_at: None,
        updated_at: None,
        created_user_id: None,
        updated_user_id: None,
        role: "user".to_string(),
        password_reset_tokens: toasty::Deferred::default(),
        refresh_tokens: toasty::Deferred::default(),
    };

    let created_user = user_repository::create(&context, initial_user).await?;

    // Update with empty strings to simulate clearing fields
    let mut user_active: axum_toasty::model::user::User = created_user.clone();
    user_active.first_name = Some("".to_string()); // empty first_name
    user_active.last_name = Some("".to_string()); // empty last_name
    user_active.phone = Some("".to_string()); // empty phone

    let updated_user = user_repository::update(&context, user_active).await?;

    // Verify optional fields were updated to empty strings
    assert_eq!(updated_user.first_name.unwrap(), "");
    assert_eq!(updated_user.last_name.unwrap(), "");
    assert_eq!(updated_user.phone.unwrap(), "");

    Ok::<_, eyre::Report>(())
}

#[tokio::test]
async fn test_search_by_ids() -> Result<(), eyre::Report> {
    let test_app = TestApp::spawn_app().await;
    let context = Context::builder(test_app.begin_transaction().await).build();

    let mut created_ids = Vec::new();
    for i in 1..=3 {
        let user = axum_toasty::model::user::User {
            email_verified_at: None,
            google_linked_at: None,
            disabled_at: None,
            storage_quota_bytes: None,
            avatar: None,
            email: format!("ids_test_{}@example.com", i),
            password: "password123@".to_string(),
            first_name: Some(format!("User{}", i)),
            last_name: Some("IdsTest".to_string()),
            display_name: None,
            id: 0,
            created_at: None,
            updated_at: None,
            created_user_id: None,
            updated_user_id: None,
            role: "user".to_string(),
            password_reset_tokens: toasty::Deferred::default(),
            refresh_tokens: toasty::Deferred::default(),
            phone: None,
        };
        let created = user_repository::create(&context, user).await?;
        created_ids.push(created.id);
    }

    // Search by specific ids
    let search_ids = vec![created_ids[0], created_ids[2]];
    let (result, _total_count) = user_repository::search(
        &context,
        &UserSearchParams {
            pinned_id: None,
            role: None,
            ids: Some(&search_ids),
            email: None,
            first_name: None,
            last_name: None,
            order_by: vec![],

            page: None,
            page_size: None,
        },
    )
    .await?;

    assert_eq!(result.len(), 2);
    let result_ids: Vec<i32> = result.iter().map(|u| u.id).collect();
    assert_eq!(result_ids, vec![created_ids[2], created_ids[0]]);

    Ok::<_, eyre::Report>(())
}

#[tokio::test]
async fn test_search_with_ordering_by_email() -> Result<(), eyre::Report> {
    let test_app = TestApp::spawn_app().await;
    let context = Context::builder(test_app.begin_transaction().await).build();

    for name in ["charlie", "alice", "bob"] {
        let user = axum_toasty::model::user::User {
            email_verified_at: None,
            google_linked_at: None,
            disabled_at: None,
            storage_quota_bytes: None,
            avatar: None,
            email: format!("{}_order_test@example.com", name),
            password: "password123@".to_string(),
            first_name: Some(name.to_string()),
            last_name: Some("OrderTest".to_string()),
            display_name: None,
            id: 0,
            created_at: None,
            updated_at: None,
            created_user_id: None,
            updated_user_id: None,
            role: "user".to_string(),
            password_reset_tokens: toasty::Deferred::default(),
            refresh_tokens: toasty::Deferred::default(),
            phone: None,
        };
        user_repository::create(&context, user).await?;
    }

    let (result, _total_count) = user_repository::search(
        &context,
        &UserSearchParams {
            pinned_id: None,
            role: None,
            last_name: Some("OrderTest"),
            ids: None,
            email: None,
            first_name: None,
            order_by: vec![(UserOrderByField::Email, SortOrder::Asc)],

            page: None,
            page_size: None,
        },
    )
    .await?;

    assert_eq!(result.len(), 3);
    assert!(result[0].email.contains("alice"));
    assert!(result[1].email.contains("bob"));
    assert!(result[2].email.contains("charlie"));

    Ok::<_, eyre::Report>(())
}

#[tokio::test]
async fn test_search_with_ordering_by_first_name_desc() -> Result<(), eyre::Report> {
    let test_app = TestApp::spawn_app().await;
    let context = Context::builder(test_app.begin_transaction().await).build();

    for (i, name) in ["Alpha", "Gamma", "Beta"].iter().enumerate() {
        let user = axum_toasty::model::user::User {
            email_verified_at: None,
            google_linked_at: None,
            disabled_at: None,
            storage_quota_bytes: None,
            avatar: None,
            email: format!("fname_order_{}@example.com", i),
            password: "password123@".to_string(),
            first_name: Some(name.to_string()),
            last_name: Some("FnameOrder".to_string()),
            display_name: None,
            id: 0,
            created_at: None,
            updated_at: None,
            created_user_id: None,
            updated_user_id: None,
            role: "user".to_string(),
            password_reset_tokens: toasty::Deferred::default(),
            refresh_tokens: toasty::Deferred::default(),
            phone: None,
        };
        user_repository::create(&context, user).await?;
    }

    let (result, _total_count) = user_repository::search(
        &context,
        &UserSearchParams {
            pinned_id: None,
            role: None,
            last_name: Some("FnameOrder"),
            ids: None,
            email: None,
            first_name: None,
            order_by: vec![(UserOrderByField::FirstName, SortOrder::Desc)],

            page: None,
            page_size: None,
        },
    )
    .await?;

    assert_eq!(result.len(), 3);
    assert_eq!(result[0].first_name.as_deref(), Some("Gamma"));
    assert_eq!(result[1].first_name.as_deref(), Some("Beta"));
    assert_eq!(result[2].first_name.as_deref(), Some("Alpha"));

    Ok::<_, eyre::Report>(())
}

#[tokio::test]
async fn test_search_with_ordering_by_last_name() -> Result<(), eyre::Report> {
    let test_app = TestApp::spawn_app().await;
    let context = Context::builder(test_app.begin_transaction().await).build();

    for (i, lname) in ["Zulu", "Alpha", "Mike"].iter().enumerate() {
        let user = axum_toasty::model::user::User {
            email_verified_at: None,
            google_linked_at: None,
            disabled_at: None,
            storage_quota_bytes: None,
            avatar: None,
            email: format!("lname_order_{}@example.com", i),
            password: "password123@".to_string(),
            first_name: Some("Same".to_string()),
            last_name: Some(lname.to_string()),
            display_name: None,
            id: 0,
            created_at: None,
            updated_at: None,
            created_user_id: None,
            updated_user_id: None,
            role: "user".to_string(),
            password_reset_tokens: toasty::Deferred::default(),
            refresh_tokens: toasty::Deferred::default(),
            phone: None,
        };
        user_repository::create(&context, user).await?;
    }

    let (result, _total_count) = user_repository::search(
        &context,
        &UserSearchParams {
            pinned_id: None,
            role: None,
            first_name: Some("Same"),
            ids: None,
            email: None,
            last_name: None,
            order_by: vec![(UserOrderByField::LastName, SortOrder::Asc)],

            page: None,
            page_size: None,
        },
    )
    .await?;

    assert_eq!(result.len(), 3);
    assert_eq!(result[0].last_name.as_deref(), Some("Alpha"));
    assert_eq!(result[1].last_name.as_deref(), Some("Mike"));
    assert_eq!(result[2].last_name.as_deref(), Some("Zulu"));

    Ok::<_, eyre::Report>(())
}

#[tokio::test]
async fn test_search_with_ordering_by_created_at() -> Result<(), eyre::Report> {
    let test_app = TestApp::spawn_app().await;
    let context = Context::builder(test_app.begin_transaction().await).build();

    for i in 1..=3 {
        let user = axum_toasty::model::user::User {
            email_verified_at: None,
            google_linked_at: None,
            disabled_at: None,
            storage_quota_bytes: None,
            avatar: None,
            email: format!("created_order_{}@example.com", i),
            password: "password123@".to_string(),
            first_name: Some(format!("User{}", i)),
            last_name: Some("CreatedOrder".to_string()),
            display_name: None,
            id: 0,
            created_at: None,
            updated_at: None,
            created_user_id: None,
            updated_user_id: None,
            role: "user".to_string(),
            password_reset_tokens: toasty::Deferred::default(),
            refresh_tokens: toasty::Deferred::default(),
            phone: None,
        };
        user_repository::create(&context, user).await?;
    }

    let (result, _total_count) = user_repository::search(
        &context,
        &UserSearchParams {
            pinned_id: None,
            role: None,
            last_name: Some("CreatedOrder"),
            ids: None,
            email: None,
            first_name: None,
            order_by: vec![(UserOrderByField::CreatedAt, SortOrder::Asc)],

            page: None,
            page_size: None,
        },
    )
    .await?;

    assert_eq!(result.len(), 3);

    Ok::<_, eyre::Report>(())
}

#[tokio::test]
async fn test_search_with_ordering_by_updated_at() -> Result<(), eyre::Report> {
    let test_app = TestApp::spawn_app().await;
    let context = Context::builder(test_app.begin_transaction().await).build();

    for i in 1..=2 {
        let user = axum_toasty::model::user::User {
            email_verified_at: None,
            google_linked_at: None,
            disabled_at: None,
            storage_quota_bytes: None,
            avatar: None,
            email: format!("updated_order_{}@example.com", i),
            password: "password123@".to_string(),
            first_name: Some(format!("User{}", i)),
            last_name: Some("UpdatedOrder".to_string()),
            display_name: None,
            id: 0,
            created_at: None,
            updated_at: None,
            created_user_id: None,
            updated_user_id: None,
            role: "user".to_string(),
            password_reset_tokens: toasty::Deferred::default(),
            refresh_tokens: toasty::Deferred::default(),
            phone: None,
        };
        user_repository::create(&context, user).await?;
    }

    let (result, _total_count) = user_repository::search(
        &context,
        &UserSearchParams {
            pinned_id: None,
            role: None,
            last_name: Some("UpdatedOrder"),
            ids: None,
            email: None,
            first_name: None,
            order_by: vec![(UserOrderByField::UpdatedAt, SortOrder::Asc)],

            page: None,
            page_size: None,
        },
    )
    .await?;

    assert_eq!(result.len(), 2);

    Ok::<_, eyre::Report>(())
}

#[test]
fn test_user_order_by_field_to_string() {
    assert_eq!(UserOrderByField::Id.to_string(), "id");
    assert_eq!(UserOrderByField::Email.to_string(), "email");
    assert_eq!(UserOrderByField::FirstName.to_string(), "first_name");
    assert_eq!(UserOrderByField::LastName.to_string(), "last_name");
    assert_eq!(UserOrderByField::CreatedAt.to_string(), "created_at");
    assert_eq!(UserOrderByField::UpdatedAt.to_string(), "updated_at");
}

#[tokio::test]
async fn test_delete_by_id() -> Result<(), eyre::Report> {
    let test_app = TestApp::spawn_app().await;
    let context = Context::builder(test_app.begin_transaction().await).build();

    let user = axum_toasty::model::user::User {
        email_verified_at: None,
        google_linked_at: None,
        disabled_at: None,
        storage_quota_bytes: None,
        avatar: None,
        email: "delete_by_id@example.com".to_string(),
        password: "password123@".to_string(),
        first_name: Some("Delete".to_string()),
        last_name: Some("ById".to_string()),
        display_name: None,
        id: 0,
        created_at: None,
        updated_at: None,
        created_user_id: None,
        updated_user_id: None,
        role: "user".to_string(),
        password_reset_tokens: toasty::Deferred::default(),
        refresh_tokens: toasty::Deferred::default(),
        phone: None,
    };
    let created = user_repository::create(&context, user).await?;
    let id = created.id;

    user_repository::delete_by_id(&context, id).await?;

    let result = user_repository::find_by_id(&context, id).await?;
    assert!(result.is_none());

    Ok::<_, eyre::Report>(())
}

#[tokio::test]
async fn test_create_and_update_with_user_context() -> Result<(), eyre::Report> {
    let test_app = TestApp::spawn_app().await;

    // First create a user without context user
    let context = Context::builder(test_app.begin_transaction().await).build();
    let user = axum_toasty::model::user::User {
        email_verified_at: None,
        google_linked_at: None,
        disabled_at: None,
        storage_quota_bytes: None,
        avatar: None,
        email: "context_user_test@example.com".to_string(),
        password: "password123@".to_string(),
        first_name: Some("Context".to_string()),
        last_name: Some("Test".to_string()),
        display_name: None,
        id: 0,
        created_at: None,
        updated_at: None,
        created_user_id: None,
        updated_user_id: None,
        role: "user".to_string(),
        password_reset_tokens: toasty::Deferred::default(),
        refresh_tokens: toasty::Deferred::default(),
        phone: None,
    };
    let created = user_repository::create(&context, user).await?;
    assert!(created.created_user_id.is_none());

    // Now create a context with a user set, and update
    let mut context = context;
    context.user = Some(created.clone());

    let mut active: axum_toasty::model::user::User = created.clone();
    active.first_name = Some("Updated".to_string());
    let updated = user_repository::update(&context, active).await?;

    assert_eq!(updated.first_name, Some("Updated".to_string()));
    assert_eq!(updated.updated_user_id, Some(created.id));

    Ok::<_, eyre::Report>(())
}
