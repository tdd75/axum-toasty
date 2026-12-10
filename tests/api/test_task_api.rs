#[cfg(test)]
mod task_api_tests {
    use crate::setup::{WEBSOCKET_TEST_LOCK, app::TestApp, fixture::login_normal_user};
    use axum_toasty::{
        config::setting::Setting,
        core::r#async::{
            messaging::MessageProducer,
            progress::{ProgressReporter, mark_task_queued},
        },
        core::broadcast::websocket::{BroadcastMessage, broadcast_to_task},
        core::caching::{cache_task_status, mark_task_alive},
        core::context::Context,
        repository::user_repository,
    };
    use futures::{SinkExt, StreamExt};
    use serde_json::json;
    use std::time::Duration;
    use tokio_tungstenite::{connect_async, tungstenite::Message};
    use uuid::Uuid;

    async fn login_and_get_access_token(test_app: &TestApp) -> String {
        async {
            let mut context = Context::builder(test_app.begin_transaction().await).build();
            let (access_token, _) = login_normal_user(&mut context).await;
            let _: () = context.commit().await?;
            Ok::<std::string::String, eyre::Report>(access_token)
        }
        .await
        .unwrap()
    }

    fn task_ws_url(test_app: &TestApp, task_id: &str, access_token: &str) -> String {
        format!(
            "ws://{}/ws/v1/task/{task_id}/?token={access_token}",
            test_app.base_url.replace("http://", "")
        )
    }

    #[tokio::test]
    async fn test_progress_updates_websocket_receives_broadcasts() {
        let _guard = WEBSOCKET_TEST_LOCK.lock().await;
        let test_app = TestApp::spawn_app().await;
        let access_token = login_and_get_access_token(&test_app).await;
        let task_id = format!("progress-task-{}", Uuid::new_v4());
        mark_task_queued(&Setting::new().redis_url, &task_id).await;
        let ws_url = task_ws_url(&test_app, &task_id, &access_token);

        let (ws_stream, _) = connect_async(&ws_url).await.expect("Failed to connect");
        let (mut write, mut read) = ws_stream.split();

        write
            .send(Message::Text(r#"{"action":"ping"}"#.to_string().into()))
            .await
            .expect("Failed to send keep-alive message");

        tokio::time::sleep(Duration::from_millis(150)).await;

        broadcast_to_task(
            &task_id,
            BroadcastMessage {
                event_type: "progress".to_string(),
                data: json!({
                    "task_id": task_id,
                    "percent": 50,
                    "stage": "processing"
                }),
            },
        )
        .await;

        let response = tokio::time::timeout(Duration::from_secs(5), read.next())
            .await
            .expect("Timed out waiting for broadcast")
            .expect("WebSocket closed before receiving broadcast")
            .expect("Failed to read WebSocket message");

        let Message::Text(text) = response else {
            panic!("Expected text frame from progress broadcast");
        };

        let payload: BroadcastMessage =
            serde_json::from_str(text.as_ref()).expect("Broadcast payload should be valid JSON");
        assert_eq!(payload.event_type, "progress");
        assert_eq!(payload.data["percent"], 50);
        assert_eq!(payload.data["stage"], "processing");

        write.send(Message::Close(None)).await.ok();
    }

    #[tokio::test]
    async fn test_progress_updates_websocket_handles_binary_messages_and_reconnects() {
        let _guard = WEBSOCKET_TEST_LOCK.lock().await;
        let test_app = TestApp::spawn_app().await;
        let access_token = login_and_get_access_token(&test_app).await;
        let task_id = format!("binary-task-{}", Uuid::new_v4());
        mark_task_queued(&Setting::new().redis_url, &task_id).await;
        let ws_url = task_ws_url(&test_app, &task_id, &access_token);

        let (first_stream, _) = connect_async(&ws_url).await.expect("Failed to connect");
        let (mut first_write, _) = first_stream.split();

        first_write
            .send(Message::Binary(vec![0_u8, 1, 2, 3].into()))
            .await
            .expect("Failed to send binary frame");
        first_write.send(Message::Close(None)).await.ok();

        tokio::time::sleep(Duration::from_millis(200)).await;

        let (second_stream, _) = connect_async(&ws_url).await.expect("Failed to reconnect");
        let (mut second_write, mut second_read) = second_stream.split();

        tokio::time::sleep(Duration::from_millis(150)).await;

        broadcast_to_task(
            &task_id,
            BroadcastMessage {
                event_type: "reconnected".to_string(),
                data: json!({
                    "task_id": task_id,
                    "status": "ready"
                }),
            },
        )
        .await;

        let response = tokio::time::timeout(Duration::from_secs(5), second_read.next())
            .await
            .expect("Timed out waiting for broadcast after reconnect")
            .expect("WebSocket closed before reconnect broadcast")
            .expect("Failed to read reconnect broadcast");

        let Message::Text(text) = response else {
            panic!("Expected text frame after reconnect");
        };

        let payload: BroadcastMessage =
            serde_json::from_str(text.as_ref()).expect("Reconnect payload should be valid JSON");
        assert_eq!(payload.event_type, "reconnected");
        assert_eq!(payload.data["status"], "ready");

        second_write.send(Message::Close(None)).await.ok();
    }

    #[tokio::test]
    async fn test_progress_updates_websocket_reports_a_lost_task_as_failed() {
        let _guard = WEBSOCKET_TEST_LOCK.lock().await;
        let test_app = TestApp::spawn_app().await;
        let access_token = login_and_get_access_token(&test_app).await;
        // Without Redis nothing can be known about the task, so nothing is sent.
        let redis_url = Setting::new().redis_url;
        if mark_task_alive(&redis_url, "redis-probe", 1).await.is_err() {
            return;
        }
        let task_id = format!("lost-task-{}", Uuid::new_v4());
        let ws_url = task_ws_url(&test_app, &task_id, &access_token);

        let (mut ws_stream, _) = connect_async(&ws_url).await.expect("Failed to connect");
        let message = tokio::time::timeout(Duration::from_secs(5), ws_stream.next())
            .await
            .expect("A lost task should be reported right away")
            .unwrap()
            .unwrap();
        let body: serde_json::Value = serde_json::from_str(message.to_text().unwrap()).unwrap();
        assert_eq!(body["data"]["task_id"], task_id.as_str());
        assert_eq!(body["data"]["status"], "failed");
    }

    #[tokio::test]
    async fn test_progress_updates_without_token_fails() {
        let _guard = WEBSOCKET_TEST_LOCK.lock().await;
        let test_app = TestApp::spawn_app().await;
        let task_id = format!("unauthorized-task-{}", Uuid::new_v4());
        let ws_url = format!(
            "ws://{}/ws/v1/task/{task_id}/",
            test_app.base_url.replace("http://", "")
        );

        let result = connect_async(&ws_url).await;

        assert!(
            result.is_err() || {
                if let Ok((ws_stream, _)) = result {
                    let (_, mut read) = ws_stream.split();
                    let msg = tokio::time::timeout(Duration::from_secs(2), read.next()).await;
                    msg.is_err() || msg.unwrap().is_none()
                } else {
                    false
                }
            },
            "Progress WebSocket should reject unauthenticated connections"
        );
    }

    #[tokio::test]
    async fn test_search_task_progress_returns_own_cached_tasks() {
        let test_app = TestApp::spawn_app().await;
        let access_token = login_and_get_access_token(&test_app).await;
        let context = Context::builder(test_app.begin_transaction().await).build();
        let user = user_repository::find_by_email(&context, "user@example.com")
            .await
            .unwrap()
            .unwrap();
        context.commit().await.unwrap();
        let own = format!("own-task-{}", Uuid::new_v4());
        let other = format!("other-task-{}", Uuid::new_v4());
        let redis_url = Setting::new().redis_url;
        let mut cached = true;
        for (task_id, user_id) in [(&own, user.id), (&other, user.id + 1000)] {
            let message = BroadcastMessage {
                event_type: "task_progress".to_string(),
                data: json!({
                    "task_id": task_id,
                    "user_id": user_id,
                    "percent": 100,
                    "status": "completed",
                    "message": "done",
                    "result": null
                }),
            };
            cached &= cache_task_status(&redis_url, task_id, &message)
                .await
                .is_ok();
        }

        let response = reqwest::Client::new()
            .get(format!(
                "http://{}/api/v1/task/?ids={own},{other},missing",
                test_app.base_url
            ))
            .bearer_auth(&access_token)
            .send()
            .await
            .unwrap();
        assert_eq!(response.status(), reqwest::StatusCode::OK);
        let body: serde_json::Value = response.json().await.unwrap();
        let items = body["items"].as_array().unwrap();
        // Without Redis nothing is cached, so only the shape can be checked.
        if cached {
            assert_eq!(items.len(), 1);
            assert_eq!(items[0]["task_id"], own.as_str());
        } else {
            assert!(items.is_empty());
        }
    }

    #[tokio::test]
    async fn test_search_task_progress_fails_tasks_whose_process_died() {
        let test_app = TestApp::spawn_app().await;
        let access_token = login_and_get_access_token(&test_app).await;
        let context = Context::builder(test_app.begin_transaction().await).build();
        let user = user_repository::find_by_email(&context, "user@example.com")
            .await
            .unwrap()
            .unwrap();
        context.commit().await.unwrap();
        let dead = format!("dead-task-{}", Uuid::new_v4());
        let alive = format!("alive-task-{}", Uuid::new_v4());
        let redis_url = Setting::new().redis_url;
        let mut cached = mark_task_alive(&redis_url, &alive, 30).await.is_ok();
        for task_id in [&dead, &alive] {
            let message = BroadcastMessage {
                event_type: "task_progress".to_string(),
                data: json!({
                    "task_id": task_id,
                    "user_id": user.id,
                    "percent": 40,
                    "status": "running",
                    "message": "working",
                    "result": null
                }),
            };
            cached &= cache_task_status(&redis_url, task_id, &message)
                .await
                .is_ok();
        }
        // Without Redis nothing is cached, which the other search test already covers.
        if !cached {
            return;
        }

        let body: serde_json::Value = reqwest::Client::new()
            .get(format!(
                "http://{}/api/v1/task/?ids={dead},{alive}",
                test_app.base_url
            ))
            .bearer_auth(&access_token)
            .send()
            .await
            .unwrap()
            .json()
            .await
            .unwrap();
        let status = |id: &str| {
            body["items"]
                .as_array()
                .unwrap()
                .iter()
                .find(|item| item["task_id"] == id)
                .map(|item| item["status"].clone())
        };
        assert_eq!(status(&dead), Some(json!("failed")));
        assert_eq!(status(&alive), Some(json!("running")));
    }

    #[tokio::test]
    async fn test_cancel_task_flags_a_running_task() {
        let test_app = TestApp::spawn_app().await;
        let access_token = login_and_get_access_token(&test_app).await;
        let context = Context::builder(test_app.begin_transaction().await).build();
        let user = user_repository::find_by_email(&context, "user@example.com")
            .await
            .unwrap()
            .unwrap();
        context.commit().await.unwrap();
        let task_id = format!("cancel-task-{}", Uuid::new_v4());
        let redis_url = Setting::new().redis_url;
        let message = BroadcastMessage {
            event_type: "task_progress".to_string(),
            data: json!({
                "task_id": task_id,
                "user_id": user.id,
                "percent": 10,
                "status": "running",
                "message": "working",
                "result": null
            }),
        };
        let cached = cache_task_status(&redis_url, &task_id, &message)
            .await
            .is_ok();

        let response = reqwest::Client::new()
            .delete(format!(
                "http://{}/api/v1/task/{task_id}/",
                test_app.base_url
            ))
            .bearer_auth(&access_token)
            .send()
            .await
            .unwrap();
        if cached {
            assert_eq!(response.status(), reqwest::StatusCode::NO_CONTENT);
            let producer = NoopProducer;
            let reporter = ProgressReporter::new(&producer, Some(redis_url), task_id, user.id);
            assert!(reporter.ensure_running().await.is_err());
        } else {
            assert_eq!(response.status(), reqwest::StatusCode::SERVICE_UNAVAILABLE);
        }
    }

    struct NoopProducer;

    #[async_trait::async_trait]
    impl MessageProducer for NoopProducer {
        async fn publish_event_json(
            &self,
            _json: &str,
            _destination: Option<&str>,
        ) -> eyre::Result<()> {
            Ok(())
        }
    }
}
