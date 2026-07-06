use axum::body::to_bytes;
use axum::extract::State;
use axum::{Json, Router, routing::get};
use axum_toasty::{
    config::setting::Setting,
    core::db::{connection::get_db, instrumented::InstrumentedDb, query_counter},
    model::user::User,
};
use http::{Method, Request, StatusCode};
use serde_json::json;
use tower::ServiceExt;

use axum_toasty::core::layer::trace_layer::{
    get_trace_layer, request_metrics_middleware, sql_query_count_middleware,
};

#[test]
fn creates_trace_layer() {
    let layer = get_trace_layer();
    assert!(std::mem::size_of_val(&layer) > 0);
}

#[tokio::test]
async fn traces_success_and_not_found_responses() {
    async fn handler() -> &'static str {
        "ok"
    }

    let app = Router::new()
        .route("/exists", get(handler))
        .layer(get_trace_layer());

    let ok = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/exists")
                .body(axum::body::Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(ok.status(), StatusCode::OK);

    let not_found = app
        .oneshot(
            Request::builder()
                .uri("/missing")
                .body(axum::body::Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(not_found.status(), StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn traces_different_methods_and_payloads() {
    async fn get_handler() -> &'static str {
        "get"
    }

    async fn post_handler(Json(payload): Json<serde_json::Value>) -> Json<serde_json::Value> {
        Json(payload)
    }

    let app = Router::new()
        .route("/test", get(get_handler).post(post_handler))
        .layer(get_trace_layer());

    let get_response = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::GET)
                .uri("/test")
                .body(axum::body::Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(get_response.status(), StatusCode::OK);

    let post_response = app
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri("/test")
                .header(http::header::CONTENT_TYPE, "application/json")
                .body(axum::body::Body::from(json!({ "ok": true }).to_string()))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(post_response.status(), StatusCode::OK);
}

#[tokio::test]
async fn sql_query_count_middleware_scopes_request_counter() {
    async fn handler() -> String {
        query_counter::increment();
        query_counter::increment();
        query_counter::current().to_string()
    }

    let app = Router::new()
        .route("/count", get(handler))
        .layer(axum::middleware::from_fn(sql_query_count_middleware));

    let response = app
        .oneshot(
            Request::builder()
                .uri("/count")
                .body(axum::body::Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(query_counter::current(), 0);
}

#[tokio::test]
async fn sql_query_count_middleware_counts_toasty_queries() {
    async fn handler(State(db): State<InstrumentedDb>) -> String {
        let mut db = db.clone();
        User::create()
            .email("query-count@example.com".to_string())
            .password("password123@".to_string())
            .first_name(Some("Query".to_string()))
            .last_name(Some("Count".to_string()))
            .phone(None)
            .role("user".to_string())
            .created_at(None)
            .updated_at(None)
            .created_user_id(None)
            .updated_user_id(None)
            .exec(&mut db)
            .await
            .unwrap();

        query_counter::current().to_string()
    }

    let mut setting = Setting::new();
    setting.database_url = "sqlite::memory:".to_string();
    let raw_db = get_db(&setting).await.unwrap();
    raw_db.push_schema().await.unwrap();
    let db = InstrumentedDb::new(raw_db);

    let app = Router::new()
        .route("/count", get(handler))
        .with_state(db)
        .layer(axum::middleware::from_fn(sql_query_count_middleware));

    let response = app
        .oneshot(
            Request::builder()
                .uri("/count")
                .body(axum::body::Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);
    let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    assert_eq!(&body[..], b"1");
    assert_eq!(query_counter::current(), 0);
}

#[tokio::test]
async fn sql_query_count_middleware_counts_transaction_queries() {
    async fn handler(State(db): State<InstrumentedDb>) -> String {
        let mut transaction = db.begin_transaction().await.unwrap();
        User::create()
            .email("transaction-query-count@example.com".to_string())
            .password("password123@".to_string())
            .first_name(Some("Transaction".to_string()))
            .last_name(Some("Count".to_string()))
            .phone(None)
            .role("user".to_string())
            .created_at(None)
            .updated_at(None)
            .created_user_id(None)
            .updated_user_id(None)
            .exec(&mut transaction)
            .await
            .unwrap();

        let count = query_counter::current();
        transaction.commit().await.unwrap();
        count.to_string()
    }

    let mut setting = Setting::new();
    setting.database_url = "sqlite::memory:".to_string();
    let raw_db = get_db(&setting).await.unwrap();
    raw_db.push_schema().await.unwrap();
    let db = InstrumentedDb::new(raw_db);

    let app = Router::new()
        .route("/count", get(handler))
        .with_state(db)
        .layer(axum::middleware::from_fn(sql_query_count_middleware));

    let response = app
        .oneshot(
            Request::builder()
                .uri("/count")
                .body(axum::body::Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);
    let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    assert_eq!(&body[..], b"1");
    assert_eq!(query_counter::current(), 0);
}

#[tokio::test]
async fn request_metrics_middleware_passes_responses_through() {
    async fn handler() -> &'static str {
        "ok"
    }

    let app = Router::new()
        .route("/items/{id}", get(handler))
        .layer(axum::middleware::from_fn(request_metrics_middleware));

    let response = app
        .oneshot(
            Request::builder()
                .uri("/items/7")
                .body(axum::body::Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);
}
