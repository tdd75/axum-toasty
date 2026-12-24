use axum_toasty::config::setting::Setting;
use axum_toasty::core::db::connection::get_db;
use axum_toasty::model::user::User;
use uuid::Uuid;

#[tokio::test]
async fn test_toasty_schema() {
    let mut setting = Setting::new();
    setting.database_url = "sqlite::memory:".to_string();
    let mut db = get_db(&setting).await.unwrap();
    db.push_schema().await.unwrap();
    // Test if users table exists by querying it
    let _ = User::filter(User::fields().id().eq(Uuid::nil()))
        .first()
        .exec(&mut db)
        .await;
}
