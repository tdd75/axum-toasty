use axum_toasty::{core::db::backup, util::storage::Storage};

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
        "postgres/20260101-200000.dump",
        "postgres/20260103-200000.dump",
        "postgres/20260102-200000.dump",
        "postgres/notes.txt",
    ])
    .await;

    let keys = backup::list(&storage).await.unwrap();

    assert_eq!(
        keys,
        [
            "postgres/20260103-200000.dump",
            "postgres/20260102-200000.dump",
            "postgres/20260101-200000.dump",
        ]
    );
}

#[tokio::test]
async fn test_prune_keeps_newest() {
    let storage = storage_with(&[
        "postgres/20260101-200000.dump",
        "postgres/20260102-200000.dump",
        "postgres/20260103-200000.dump",
    ])
    .await;

    backup::prune(&storage, 2).await.unwrap();

    assert_eq!(
        backup::list(&storage).await.unwrap(),
        [
            "postgres/20260103-200000.dump",
            "postgres/20260102-200000.dump",
        ]
    );
}

#[tokio::test]
async fn test_restore_without_backups_fails() {
    let storage = storage_with(&[]).await;

    let error = backup::restore("postgresql://unused", &storage, None)
        .await
        .unwrap_err();

    assert!(error.to_string().contains("No backups found"));
}
