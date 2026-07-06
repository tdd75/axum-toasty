use axum::http::StatusCode;
use axum_toasty::{
    core::{
        context::Context,
        db::uow::new_transaction,
        dto::{error_dto::ErrorDTO, response_dto::ResponseDTO},
    },
    model::user::User,
    repository::user_repository,
};

use crate::setup::app::TestApp;

#[tokio::test]
async fn test_new_transaction_commits_successful_result() {
    let test_app = TestApp::spawn_db_only().await;
    let app_state = test_app.create_app_state();

    let result: Result<ResponseDTO<()>, ErrorDTO> =
        new_transaction(&app_state, None, None, |context| {
            Box::pin(async move {
                user_repository::create(
                    context,
                    User {
                        email: "uow-commit@example.com".to_string(),
                        password: "password".to_string(),
                        ..Default::default()
                    },
                )
                .await
                .map_err(ErrorDTO::map_internal_error)?;

                Ok(ResponseDTO::new(StatusCode::CREATED, ()))
            })
        })
        .await;

    assert!(result.is_ok());

    let context = Context::builder(test_app.begin_transaction().await).build();
    assert!(
        user_repository::find_by_email(&context, "uow-commit@example.com")
            .await
            .unwrap()
            .is_some()
    );
    context.rollback().await.unwrap();
}

#[tokio::test]
async fn test_new_transaction_rolls_back_failed_result() {
    let test_app = TestApp::spawn_db_only().await;
    let app_state = test_app.create_app_state();

    let result: Result<ResponseDTO<()>, ErrorDTO> =
        new_transaction(&app_state, None, None, |context| {
            Box::pin(async move {
                user_repository::create(
                    context,
                    User {
                        email: "uow-rollback@example.com".to_string(),
                        password: "password".to_string(),
                        ..Default::default()
                    },
                )
                .await
                .map_err(ErrorDTO::map_internal_error)?;

                Err(ErrorDTO::new(StatusCode::CONFLICT, "rollback".to_string()))
            })
        })
        .await;

    assert_eq!(result.unwrap_err().status, StatusCode::CONFLICT);

    let context = Context::builder(test_app.begin_transaction().await).build();
    assert!(
        user_repository::find_by_email(&context, "uow-rollback@example.com")
            .await
            .unwrap()
            .is_none()
    );
    context.rollback().await.unwrap();
}
