use std::{cell::Cell, future::Future};

tokio::task_local! {
    static SQL_QUERY_COUNT: Cell<usize>;
}

pub async fn scope<F>(future: F) -> F::Output
where
    F: Future,
{
    SQL_QUERY_COUNT.scope(Cell::new(0), future).await
}

pub fn increment() {
    let _ = SQL_QUERY_COUNT.try_with(|count| {
        count.set(count.get().saturating_add(1));
    });
}

pub fn current() -> usize {
    SQL_QUERY_COUNT.try_with(Cell::get).unwrap_or_default()
}
