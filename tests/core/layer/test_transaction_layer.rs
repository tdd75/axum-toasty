use axum::{
    Router,
    body::Body,
    extract::Extension,
    http::{Request, StatusCode},
    middleware,
    routing::get,
};
use axum_toasty::core::{context::Context, layer::transaction_layer::transaction_middleware};
use axum_toasty::{model::user::User, repository::user_repository};
use tower::ServiceExt;

use crate::setup::app::TestApp;

#[tokio::test]
async fn test_transaction_middleware_injects_context() {
    let test_app = TestApp::spawn_db_only().await;
    let app_state = test_app.create_app_state();

    let app = Router::new()
        .route(
            "/test",
            get(|Extension(ctx): Extension<Context>| async move {
                assert!(ctx.user.is_none());
                StatusCode::OK
            }),
        )
        .route_layer(middleware::from_fn_with_state(
            app_state.clone(),
            transaction_middleware,
        ))
        .with_state(app_state);

    let response = app
        .oneshot(Request::builder().uri("/test").body(Body::empty()).unwrap())
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);
}

#[tokio::test]
async fn test_transaction_middleware_preserves_error_statuses() {
    let test_app = TestApp::spawn_db_only().await;
    let app_state = test_app.create_app_state();

    let app =
        Router::new()
            .route(
                "/test",
                get(|Extension(_ctx): Extension<Context>| async move {
                    StatusCode::INTERNAL_SERVER_ERROR
                }),
            )
            .route_layer(middleware::from_fn_with_state(
                app_state.clone(),
                transaction_middleware,
            ))
            .with_state(app_state);

    let response = app
        .oneshot(Request::builder().uri("/test").body(Body::empty()).unwrap())
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::INTERNAL_SERVER_ERROR);
}

#[tokio::test]
async fn test_transaction_middleware_handles_cloned_context() {
    let test_app = TestApp::spawn_db_only().await;
    let app_state = test_app.create_app_state();

    let app = Router::new()
        .route(
            "/test",
            get(|Extension(ctx): Extension<Context>| async move {
                let _clone = ctx.clone();
                StatusCode::FOUND
            }),
        )
        .route_layer(middleware::from_fn_with_state(
            app_state.clone(),
            transaction_middleware,
        ))
        .with_state(app_state);

    let response = app
        .oneshot(Request::builder().uri("/test").body(Body::empty()).unwrap())
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::FOUND);
}

#[tokio::test]
async fn test_transaction_middleware_commits_successful_response() {
    let test_app = TestApp::spawn_db_only().await;
    let app_state = test_app.create_app_state();

    let app = Router::new()
        .route(
            "/test",
            get(|Extension(context): Extension<Context>| async move {
                user_repository::create(
                    &context,
                    User {
                        email: "middleware-commit@example.com".to_string(),
                        password: "password".to_string(),
                        ..Default::default()
                    },
                )
                .await
                .unwrap();

                StatusCode::CREATED
            }),
        )
        .route_layer(middleware::from_fn_with_state(
            app_state.clone(),
            transaction_middleware,
        ))
        .with_state(app_state);

    let response = app
        .oneshot(Request::builder().uri("/test").body(Body::empty()).unwrap())
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::CREATED);

    let context = Context::builder(test_app.begin_transaction().await).build();
    assert!(
        user_repository::find_by_email(&context, "middleware-commit@example.com")
            .await
            .unwrap()
            .is_some()
    );
    context.rollback().await.unwrap();
}

#[tokio::test]
async fn test_transaction_middleware_rolls_back_error_response() {
    let test_app = TestApp::spawn_db_only().await;
    let app_state = test_app.create_app_state();

    let app = Router::new()
        .route(
            "/test",
            get(|Extension(context): Extension<Context>| async move {
                user_repository::create(
                    &context,
                    User {
                        email: "middleware-rollback@example.com".to_string(),
                        password: "password".to_string(),
                        ..Default::default()
                    },
                )
                .await
                .unwrap();

                StatusCode::BAD_REQUEST
            }),
        )
        .route_layer(middleware::from_fn_with_state(
            app_state.clone(),
            transaction_middleware,
        ))
        .with_state(app_state);

    let response = app
        .oneshot(Request::builder().uri("/test").body(Body::empty()).unwrap())
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::BAD_REQUEST);

    let context = Context::builder(test_app.begin_transaction().await).build();
    assert!(
        user_repository::find_by_email(&context, "middleware-rollback@example.com")
            .await
            .unwrap()
            .is_none()
    );
    context.rollback().await.unwrap();
}
