use axum_toasty::core::context::Context;
use reqwest::{Client, StatusCode};
use serde_json::{Value, json};

use crate::setup::{
    app::TestApp,
    fixture::{login_admin_user, login_normal_user},
};

fn url(test_app: &TestApp, path: &str) -> String {
    format!("http://{}/api/v1/feedback/{path}", test_app.base_url)
}

#[tokio::test]
async fn test_feedback_lifecycle_and_permissions() {
    let test_app = TestApp::spawn_app().await;
    let mut context = Context::builder(test_app.begin_transaction().await).build();
    let (user_token, _) = login_normal_user(&mut context).await;
    let (admin_token, _) = login_admin_user(&mut context).await;
    context.commit().await.unwrap();
    let client = Client::new();

    // Blank title or message is rejected.
    let invalid = client
        .post(url(&test_app, ""))
        .bearer_auth(&user_token)
        .json(&json!({
            "kind": "bug",
            "title": "   ",
            "message": "Broken button"
        }))
        .send()
        .await
        .unwrap();
    assert_eq!(invalid.status(), StatusCode::BAD_REQUEST);

    // Normal user submits a bug report.
    let created_res = client
        .post(url(&test_app, ""))
        .bearer_auth(&user_token)
        .header("User-Agent", "StarterTestBrowser/1.0")
        .json(&json!({
            "kind": "bug",
            "title": "  Video padding looks off  ",
            "message": "  Left and right margin on portrait mode.  ",
            "page_url": "/user/videos"
        }))
        .send()
        .await
        .unwrap();
    assert_eq!(created_res.status(), StatusCode::CREATED);
    let created: Value = created_res.json().await.unwrap();
    let user_feedback_id = created["id"].as_str().unwrap().to_string();
    assert_eq!(created["kind"], "bug");
    assert_eq!(created["status"], "open");
    assert_eq!(created["title"], "Video padding looks off");
    assert_eq!(
        created["message"],
        "Left and right margin on portrait mode."
    );
    assert_eq!(created["page_url"], "/user/videos");
    assert_eq!(created["user_agent"], "StarterTestBrowser/1.0");
    assert_eq!(created["user_email"], "user@example.com");

    // Admin also submits a suggestion.
    let admin_created: Value = client
        .post(url(&test_app, ""))
        .bearer_auth(&admin_token)
        .json(&json!({
            "kind": "suggestion",
            "title": "Add dark reader sepia preset",
            "message": "Would love a warmer sepia tone."
        }))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    let admin_feedback_id = admin_created["id"].as_str().unwrap().to_string();

    // Normal user only sees their own feedback.
    let user_list: Value = client
        .get(url(&test_app, ""))
        .bearer_auth(&user_token)
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(user_list["count"], 1);
    assert_eq!(user_list["items"][0]["id"], user_feedback_id);

    // Admin sees all feedback, can filter by kind, or filter to own with mine=true.
    let admin_all: Value = client
        .get(url(&test_app, ""))
        .bearer_auth(&admin_token)
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(admin_all["count"], 2);

    let admin_bugs: Value = client
        .get(url(&test_app, "?kind=bug"))
        .bearer_auth(&admin_token)
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(admin_bugs["count"], 1);
    assert_eq!(admin_bugs["items"][0]["id"], user_feedback_id);

    let admin_mine: Value = client
        .get(url(&test_app, "?mine=true"))
        .bearer_auth(&admin_token)
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(admin_mine["count"], 1);
    assert_eq!(admin_mine["items"][0]["id"], admin_feedback_id);

    // Normal user cannot update status or admin_note.
    let forbidden_patch = client
        .patch(url(&test_app, &format!("{user_feedback_id}/")))
        .bearer_auth(&user_token)
        .json(&json!({"status": "resolved"}))
        .send()
        .await
        .unwrap();
    assert_eq!(forbidden_patch.status(), StatusCode::FORBIDDEN);

    // Admin updates status and leaves a reply note.
    let updated_res = client
        .patch(url(&test_app, &format!("{user_feedback_id}/")))
        .bearer_auth(&admin_token)
        .json(&json!({
            "status": "resolved",
            "admin_note": "Fixed in latest release!"
        }))
        .send()
        .await
        .unwrap();
    assert_eq!(updated_res.status(), StatusCode::OK);
    let updated: Value = updated_res.json().await.unwrap();
    assert_eq!(updated["status"], "resolved");
    assert_eq!(updated["admin_note"], "Fixed in latest release!");

    // Normal user cannot delete someone else's feedback.
    let not_found_del = client
        .delete(url(&test_app, &format!("{admin_feedback_id}/")))
        .bearer_auth(&user_token)
        .send()
        .await
        .unwrap();
    assert_eq!(not_found_del.status(), StatusCode::NOT_FOUND);

    // Normal user can delete their own feedback.
    let owner_del = client
        .delete(url(&test_app, &format!("{user_feedback_id}/")))
        .bearer_auth(&user_token)
        .send()
        .await
        .unwrap();
    assert_eq!(owner_del.status(), StatusCode::NO_CONTENT);

    // Admin can delete remaining feedback.
    let admin_del = client
        .delete(url(&test_app, &format!("{admin_feedback_id}/")))
        .bearer_auth(&admin_token)
        .send()
        .await
        .unwrap();
    assert_eq!(admin_del.status(), StatusCode::NO_CONTENT);
}
