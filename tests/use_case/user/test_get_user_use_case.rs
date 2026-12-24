use crate::setup::app::*;
use uuid::Uuid;

use axum_toasty::core::context::Context;
use axum_toasty::dto::user_dto::UserCreateDTO;
use axum_toasty::use_case::user::create_user_use_case;
use axum_toasty::use_case::user::get_user_use_case;

#[tokio::test]
async fn test_get_user_success() -> Result<(), eyre::Report> {
    let test_app = TestApp::spawn_app().await;
    let context = Context::builder(test_app.begin_transaction().await).build();

    // First create a user to get
    let create_dto = UserCreateDTO {
        role: None,
        email: "get_test@example.com".to_string(),
        password: "TestP@ssw0rd".to_string(),
        first_name: Some("Get".to_string()),
        last_name: Some("Test".to_string()),
        phone: Some("+11234567890".to_string()),
    };

    let created_user = create_user_use_case::execute(&context, create_dto).await?;

    // Get the user
    let retrieved_user = get_user_use_case::execute(&context, created_user.data.id).await?;

    // Verify the retrieved user matches what we created
    assert_eq!(retrieved_user.data.email, "get_test@example.com");
    assert_eq!(retrieved_user.data.first_name.unwrap(), "Get");
    assert_eq!(retrieved_user.data.last_name.unwrap(), "Test");
    assert_eq!(retrieved_user.data.phone.unwrap(), "+11234567890");

    Ok::<_, eyre::Report>(())
}

#[tokio::test]
async fn test_get_nonexistent_user() -> Result<(), eyre::Report> {
    let test_app = TestApp::spawn_app().await;
    let context = Context::builder(test_app.begin_transaction().await).build();

    // Try to get a user with a non-existent ID
    let result = get_user_use_case::execute(&context, Uuid::from_u128(999999)).await;

    // Should return an error
    assert!(result.is_err());

    Ok::<_, eyre::Report>(())
}
