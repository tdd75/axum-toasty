use axum_toasty::core::db::query_counter::{current, increment, scope};

#[test]
fn returns_zero_outside_scope() {
    increment();

    assert_eq!(current(), 0);
}

#[tokio::test]
async fn counts_queries_inside_scope() {
    let count = scope(async {
        increment();
        increment();
        current()
    })
    .await;

    assert_eq!(count, 2);
    assert_eq!(current(), 0);
}
