use axum_toasty::{
    model::upload::Upload, task::upload_task::clean_pending_uploads, util::storage::Storage,
};
use chrono::{Duration, Utc};
use uuid::Uuid;

use crate::setup::app::TestApp;

#[tokio::test]
async fn test_clean_pending_uploads_removes_only_stale_pending() {
    let test_app = TestApp::spawn_db_only().await;
    let storage = Storage::memory("http://storage.test").unwrap();
    let old = (Utc::now() - Duration::hours(48)).to_rfc3339();
    let now = Utc::now().to_rfc3339();

    let mut db = test_app.db.clone();
    for (key, status, created_at) in [
        ("avatar/1/stale.png", "pending", &old),
        ("avatar/1/fresh.png", "pending", &now),
        ("avatar/1/used.png", "attached", &old),
    ] {
        storage.operator().write(key, b"x".to_vec()).await.unwrap();
        Upload::create()
            .user_id(Uuid::nil())
            .kind("avatar")
            .object_key(key)
            .content_type("image/png")
            .size(1)
            .status(status)
            .created_at(created_at.as_str())
            .exec(&mut db)
            .await
            .unwrap();
    }

    clean_pending_uploads(test_app.db.clone(), &storage)
        .await
        .unwrap();

    let keys: Vec<String> = Upload::all()
        .exec(&mut db)
        .await
        .unwrap()
        .into_iter()
        .map(|upload| upload.object_key)
        .collect();
    assert_eq!(keys.len(), 2);
    assert!(!keys.contains(&"avatar/1/stale.png".to_string()));
    assert!(
        !storage
            .operator()
            .exists("avatar/1/stale.png")
            .await
            .unwrap()
    );
    assert!(
        storage
            .operator()
            .exists("avatar/1/used.png")
            .await
            .unwrap()
    );
}
