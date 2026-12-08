use axum_toasty::{core::db::backup, util::storage::Storage};

const PREFIX: &str = "postgres/example.com/";

async fn storage_with(keys: &[&str]) -> Storage {
    let storage = Storage::memory("http://localhost").unwrap();
    for key in keys {
        storage
            .operator()
            .write(key, b"dump".to_vec())
            .await
            .unwrap();
    }
    storage
}

#[tokio::test]
async fn test_list_returns_newest_first() {
    let storage = storage_with(&[
        "postgres/example.com/20260101-200000.dump",
        "postgres/example.com/20260103-200000.dump",
        "postgres/example.com/20260102-200000.dump",
        "postgres/example.com/notes.txt",
        "postgres/localhost/20260104-200000.dump",
    ])
    .await;

    let keys = backup::list(&storage, PREFIX).await.unwrap();

    assert_eq!(
        keys,
        [
            "postgres/example.com/20260103-200000.dump",
            "postgres/example.com/20260102-200000.dump",
            "postgres/example.com/20260101-200000.dump",
        ]
    );
}

#[tokio::test]
async fn test_prune_keeps_newest() {
    let storage = storage_with(&[
        "postgres/example.com/20260101-200000.dump",
        "postgres/example.com/20260102-200000.dump",
        "postgres/example.com/20260103-200000.dump",
    ])
    .await;

    backup::prune(&storage, PREFIX, 2).await.unwrap();

    assert_eq!(
        backup::list(&storage, PREFIX).await.unwrap(),
        [
            "postgres/example.com/20260103-200000.dump",
            "postgres/example.com/20260102-200000.dump",
        ]
    );
}

#[tokio::test]
async fn test_restore_without_backups_fails() {
    let storage = storage_with(&[]).await;

    let error = backup::restore("postgresql://unused", &storage, PREFIX, None)
        .await
        .unwrap_err();

    assert!(error.to_string().contains("No backups found"));
}

#[test]
fn test_prefix_uses_app_host() {
    assert_eq!(
        backup::prefix("https://dev.example.com"),
        "postgres/dev.example.com/"
    );
    assert_eq!(
        backup::prefix("http://localhost:8000"),
        "postgres/localhost/"
    );
}
