use crate::setup::app::TestApp;
use uuid::Uuid;

use axum_toasty::dto::user_dto::UserCreateDTO;
use axum_toasty::service::user_service;
use axum_toasty::{core::context::Context, use_case::user::create_user_use_case};

#[tokio::test]
async fn test_read_user_service_success() -> Result<(), eyre::Report> {
    let test_app = TestApp::spawn_app().await;

    // Create a user first
    let dto = UserCreateDTO {
        role: None,
        email: "service_test@example.com".to_string(),
        password: "password123@".to_string(),
        first_name: Some("Service".to_string()),
        last_name: Some("Test".to_string()),
        phone: Some("+11234567890".to_string()),
    };

    let context = Context::builder(test_app.begin_transaction().await).build();
    let created_user = create_user_use_case::execute(&context, dto).await.unwrap();

    // Test read service
    let result = user_service::read(&context, created_user.data.id).await;

    assert!(result.is_ok());
    let user = result.unwrap();
    assert_eq!(user.email, "service_test@example.com");

    Ok::<_, eyre::Report>(())
}

#[tokio::test]
async fn test_read_user_service_not_found() -> Result<(), eyre::Report> {
    let test_app = TestApp::spawn_app().await;

    // Test with non-existent ID
    let context = Context::builder(test_app.begin_transaction().await).build();
    let result = user_service::read(&context, Uuid::from_u128(999999)).await;

    assert!(result.is_err());
    assert!(result.unwrap_err().to_string().contains("not found"));

    Ok::<_, eyre::Report>(())
}

#[tokio::test]
async fn test_validate_unique_email_success() -> Result<(), eyre::Report> {
    let test_app = TestApp::spawn_app().await;

    // Test with a unique email
    let context = Context::builder(test_app.begin_transaction().await).build();
    let result = user_service::validate_unique_email(&context, "unique@example.com", None).await;

    assert!(result.is_ok());

    Ok::<_, eyre::Report>(())
}

#[tokio::test]
async fn test_validate_unique_email_duplicate() -> Result<(), eyre::Report> {
    let test_app = TestApp::spawn_app().await;

    // Create a user first
    let dto = UserCreateDTO {
        role: None,
        email: "existing@example.com".to_string(),
        password: "password123@".to_string(),
        first_name: Some("Existing".to_string()),
        last_name: Some("User".to_string()),
        phone: Some("+11234567890".to_string()),
    };

    let context = Context::builder(test_app.begin_transaction().await).build();
    create_user_use_case::execute(&context, dto).await.unwrap();

    // Test with existing email
    let result = user_service::validate_unique_email(&context, "existing@example.com", None).await;

    assert!(result.is_err());
    assert!(result.unwrap_err().to_string().contains("already exists"));

    Ok::<_, eyre::Report>(())
}

#[tokio::test]
async fn test_validate_unique_email_exclude_self() -> Result<(), eyre::Report> {
    let test_app = TestApp::spawn_app().await;

    // Create a user first
    let dto = UserCreateDTO {
        role: None,
        email: "exclude_test@example.com".to_string(),
        password: "password123@".to_string(),
        first_name: Some("Exclude".to_string()),
        last_name: Some("Test".to_string()),
        phone: Some("+11234567890".to_string()),
    };

    let context = Context::builder(test_app.begin_transaction().await).build();
    let created_user = create_user_use_case::execute(&context, dto).await.unwrap();

    // Test with same email but excluding the user's own ID (should pass)
    let result = user_service::validate_unique_email(
        &context,
        "exclude_test@example.com",
        Some(created_user.data.id),
    )
    .await;

    assert!(result.is_ok());

    Ok::<_, eyre::Report>(())
}

#[tokio::test]
async fn test_validate_unique_email_exclude_different_id() -> Result<(), eyre::Report> {
    let test_app = TestApp::spawn_app().await;

    // Create a user first
    let dto = UserCreateDTO {
        role: None,
        email: "exclude_diff@example.com".to_string(),
        password: "password123@".to_string(),
        first_name: Some("Different".to_string()),
        last_name: Some("User".to_string()),
        phone: Some("+11234567890".to_string()),
    };

    let context = Context::builder(test_app.begin_transaction().await).build();
    create_user_use_case::execute(&context, dto).await.unwrap();

    // Test with same email but excluding a different ID (should fail)
    let result = user_service::validate_unique_email(
        &context,
        "exclude_diff@example.com",
        Some(Uuid::from_u128(999999)),
    )
    .await;

    assert!(result.is_err());
    assert!(result.unwrap_err().to_string().contains("already exists"));

    Ok::<_, eyre::Report>(())
}

#[tokio::test]
async fn test_fetch_created_users_success() -> Result<(), eyre::Report> {
    let test_app = TestApp::spawn_app().await;

    // Create users first
    let creator_dto = UserCreateDTO {
        role: None,
        email: "creator@example.com".to_string(),
        password: "password123@".to_string(),
        first_name: Some("Creator".to_string()),
        last_name: Some("User".to_string()),
        phone: Some("+11234567890".to_string()),
    };

    let context = Context::builder(test_app.begin_transaction().await).build();
    let creator = create_user_use_case::execute(&context, creator_dto)
        .await
        .unwrap();

    // Create another user that references the creator
    let user_dto = UserCreateDTO {
        role: None,
        email: "created_by@example.com".to_string(),
        password: "password123@".to_string(),
        first_name: Some("Created".to_string()),
        last_name: Some("By".to_string()),
        phone: Some("+11234567890".to_string()),
    };
    let user = create_user_use_case::execute(&context, user_dto)
        .await
        .unwrap();

    // Manually set created_user_id
    // Fetch the user entity from database
    let mut db = context.txn();
    let user_entity = axum_toasty::model::user::User::filter(
        axum_toasty::model::user::User::fields()
            .id()
            .eq(user.data.id),
    )
    .get(&mut db)
    .await
    .unwrap();

    let mut active_user = user_entity;
    active_user.created_user_id = Some(creator.data.id);
    let created_user_id = active_user.created_user_id;
    active_user
        .update()
        .created_user_id(created_user_id)
        .exec(&mut db)
        .await
        .unwrap();

    // Test build_user_map with created users
    let users: Vec<axum_toasty::model::user::User> = vec![active_user.clone()];
    let created_user_ids: Vec<Uuid> = users.iter().filter_map(|u| u.created_user_id).collect();
    let result = user_service::build_user_map(&context, &created_user_ids).await;

    assert!(result.is_ok());
    let created_users_map = result.unwrap();
    assert_eq!(created_users_map.len(), 1);
    assert!(created_users_map.contains_key(&creator.data.id));

    Ok::<_, eyre::Report>(())
}

#[tokio::test]
async fn test_fetch_created_users_empty() -> Result<(), eyre::Report> {
    let test_app = TestApp::spawn_app().await;

    let context = Context::builder(test_app.begin_transaction().await).build();

    // Test with empty users list
    let users: Vec<axum_toasty::model::user::User> = vec![];
    let created_user_ids: Vec<Uuid> = users.iter().filter_map(|u| u.created_user_id).collect();
    let result = user_service::build_user_map(&context, &created_user_ids).await;

    assert!(result.is_ok());
    let created_users_map = result.unwrap();
    assert_eq!(created_users_map.len(), 0);

    Ok::<_, eyre::Report>(())
}

#[tokio::test]
async fn test_fetch_updated_users_success() -> Result<(), eyre::Report> {
    let test_app = TestApp::spawn_app().await;

    // Create users first
    let updater_dto = UserCreateDTO {
        role: None,
        email: "updater@example.com".to_string(),
        password: "password123@".to_string(),
        first_name: Some("Updater".to_string()),
        last_name: Some("User".to_string()),
        phone: Some("+11234567890".to_string()),
    };

    let context = Context::builder(test_app.begin_transaction().await).build();
    let updater = create_user_use_case::execute(&context, updater_dto)
        .await
        .unwrap();

    // Create another user that references the updater
    let user_dto = UserCreateDTO {
        role: None,
        email: "updated_by@example.com".to_string(),
        password: "password123@".to_string(),
        first_name: Some("Updated".to_string()),
        last_name: Some("By".to_string()),
        phone: Some("+11234567890".to_string()),
    };
    let user = create_user_use_case::execute(&context, user_dto)
        .await
        .unwrap();

    // Manually set updated_user_id
    // Fetch the user entity from database
    let mut db = context.txn();
    let user_entity = axum_toasty::model::user::User::filter(
        axum_toasty::model::user::User::fields()
            .id()
            .eq(user.data.id),
    )
    .get(&mut db)
    .await
    .unwrap();

    let mut active_user = user_entity;
    active_user.updated_user_id = Some(updater.data.id);
    let updated_user_id = active_user.updated_user_id;
    active_user
        .update()
        .updated_user_id(updated_user_id)
        .exec(&mut db)
        .await
        .unwrap();

    // Test build_user_map with updated users
    let users: Vec<axum_toasty::model::user::User> = vec![active_user.clone()];
    let updated_user_ids: Vec<Uuid> = users.iter().filter_map(|u| u.updated_user_id).collect();
    let result = user_service::build_user_map(&context, &updated_user_ids).await;

    assert!(result.is_ok());
    let updated_users_map = result.unwrap();
    assert_eq!(updated_users_map.len(), 1);
    assert!(updated_users_map.contains_key(&updater.data.id));

    Ok::<_, eyre::Report>(())
}

#[tokio::test]
async fn test_fetch_updated_users_empty() -> Result<(), eyre::Report> {
    let test_app = TestApp::spawn_app().await;

    let context = Context::builder(test_app.begin_transaction().await).build();

    // Test with empty users list
    let users: Vec<axum_toasty::model::user::User> = vec![];
    let updated_user_ids: Vec<Uuid> = users.iter().filter_map(|u| u.updated_user_id).collect();
    let result = user_service::build_user_map(&context, &updated_user_ids).await;

    assert!(result.is_ok());
    let updated_users_map = result.unwrap();
    assert_eq!(updated_users_map.len(), 0);

    Ok::<_, eyre::Report>(())
}
