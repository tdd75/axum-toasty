use async_trait::async_trait;
use axum::http::HeaderMap;
use serde::Serialize;
use uuid::Uuid;

use crate::{
    config::setting::Setting,
    constant::{ROLE_USER, UPLOAD_STATUS_ATTACHED, UploadKind},
    core::context::Context,
    model::{folder::Folder, upload::Upload, user::User},
    repository::{
        folder_repository, upload_repository,
        user_repository::{self, UserSearchParams},
    },
    service::{auth::session_service, upload_service, user_service},
    util::storage::Storage,
};

use super::{Runbook, RunbookError, RunbookExecutionResult, RunbookMetadata};

const SEED_NAME: &str = "bench-seed";
const CLEANUP_NAME: &str = "bench-cleanup";
/// Every benchmark account matches this so cleanup never touches real users.
const EMAIL_PREFIX: &str = "bench-";
const EMAIL_DOMAIN: &str = "@bench.invalid";
const FOLDERS_PER_USER: usize = 4;
/// Seeded files are records only; nothing is stored under this prefix.
const SEEDED_KEY_PREFIX: &str = "bench/";
const CONTENT_TYPES: [(&str, &str); 4] = [
    ("pdf", "application/pdf"),
    ("jpg", "image/jpeg"),
    (
        "docx",
        "application/vnd.openxmlformats-officedocument.wordprocessingml.document",
    ),
    ("mp4", "video/mp4"),
];

#[derive(Serialize)]
struct BenchSession {
    email: String,
    access: String,
    refresh: String,
}

pub struct BenchSeed;

#[async_trait]
impl Runbook for BenchSeed {
    fn metadata(&self) -> RunbookMetadata {
        RunbookMetadata {
            name: SEED_NAME,
            description: "Create signed-in benchmark users with folders and files, writing their sessions as JSON",
            usage: "runbook run bench-seed --users 300 --files 30 --out bench-sessions.json",
        }
    }

    async fn run(
        &self,
        _setting: &Setting,
        context: &Context,
        args: &[String],
    ) -> Result<RunbookExecutionResult, RunbookError> {
        let users = number_arg(args, "--users", 300)?;
        let files = number_arg(args, "--files", 30)?;
        let out = string_arg(args, "--out").unwrap_or("bench-sessions.json");

        let mut sessions = Vec::with_capacity(users);
        for index in 1..=users {
            sessions.push(seed_user(context, index, files).await?);
        }

        let json = serde_json::to_vec(&sessions).map_err(RunbookError::internal_error)?;
        std::fs::write(out, json).map_err(RunbookError::internal_error)?;

        Ok(RunbookExecutionResult::new(
            SEED_NAME,
            format!(
                "Created {users} benchmark user(s) with {files} file(s) each; sessions written to {out}"
            ),
        ))
    }
}

pub struct BenchCleanup;

#[async_trait]
impl Runbook for BenchCleanup {
    fn metadata(&self) -> RunbookMetadata {
        RunbookMetadata {
            name: CLEANUP_NAME,
            description: "Delete every benchmark user created by bench-seed with their sessions, folders, files and stored objects",
            usage: "runbook run bench-cleanup",
        }
    }

    async fn run(
        &self,
        setting: &Setting,
        context: &Context,
        _args: &[String],
    ) -> Result<RunbookExecutionResult, RunbookError> {
        let storage = setting
            .s3
            .as_ref()
            .map(Storage::s3)
            .transpose()
            .map_err(RunbookError::internal_error)?;

        let (users, _) = user_repository::search(
            context,
            &UserSearchParams {
                email: Some(EMAIL_DOMAIN),
                ..Default::default()
            },
        )
        .await
        .map_err(RunbookError::internal_error)?;

        let mut deleted = 0;
        for user in users.into_iter().filter(|user| is_bench_email(&user.email)) {
            let keys: Vec<String> = upload_repository::find_by_user(context, user.id)
                .await
                .map_err(RunbookError::internal_error)?
                .into_iter()
                .flat_map(upload_service::stored_keys)
                .filter(|key| !key.starts_with(SEEDED_KEY_PREFIX))
                .collect();
            user_service::delete_user(context, user.id)
                .await
                .map_err(|error| RunbookError::internal_error(error.message))?;
            // Only objects uploaded during the run exist in storage.
            if let Some(storage) = &storage {
                for key in keys {
                    if let Err(error) = storage.delete(&key).await {
                        tracing::warn!(%key, %error, "Failed to delete benchmark object");
                    }
                }
            }
            deleted += 1;
        }

        Ok(RunbookExecutionResult::new(
            CLEANUP_NAME,
            format!("Deleted {deleted} benchmark user(s)"),
        ))
    }
}

fn bench_email(index: usize) -> String {
    format!("{EMAIL_PREFIX}{index}{EMAIL_DOMAIN}")
}

fn is_bench_email(email: &str) -> bool {
    email.starts_with(EMAIL_PREFIX) && email.ends_with(EMAIL_DOMAIN)
}

async fn seed_user(
    context: &Context,
    index: usize,
    files: usize,
) -> Result<BenchSession, RunbookError> {
    let email = bench_email(index);
    if user_repository::find_by_email(context, &email)
        .await
        .map_err(RunbookError::internal_error)?
        .is_some()
    {
        return Err(RunbookError::bad_request(format!(
            "{email} already exists; run bench-cleanup first"
        )));
    }

    let user = user_repository::create(context, bench_user(email.clone()))
        .await
        .map_err(RunbookError::internal_error)?;

    let mut folder_ids = vec![None];
    for number in 1..=FOLDERS_PER_USER {
        let folder = folder_repository::create(
            context,
            Folder {
                user_id: user.id,
                name: format!("Folder {number}"),
                ..Default::default()
            },
        )
        .await
        .map_err(RunbookError::internal_error)?;
        folder_ids.push(Some(folder.id));
    }

    for number in 0..files {
        let (extension, content_type) = CONTENT_TYPES[number % CONTENT_TYPES.len()];
        upload_repository::create(
            context,
            Upload {
                user_id: user.id,
                kind: UploadKind::File.as_ref().to_string(),
                object_key: format!("{SEEDED_KEY_PREFIX}{}/{number}.{extension}", user.id),
                folder_id: folder_ids[number % folder_ids.len()],
                name: Some(format!("Document {number}.{extension}")),
                content_type: content_type.to_string(),
                size: 50_000 + (number as i64 * 37_000),
                status: UPLOAD_STATUS_ATTACHED.to_string(),
                ..Default::default()
            },
        )
        .await
        .map_err(RunbookError::internal_error)?;
    }

    let (access, refresh) = session_service::generate_token_pair(user.id, true)
        .await
        .map_err(|error| RunbookError::internal_error(error.message))?;
    session_service::create_refresh_token_record(context, user.id, &refresh, &HeaderMap::new())
        .await
        .map_err(|error| RunbookError::internal_error(error.message))?;

    Ok(BenchSession {
        email,
        access,
        refresh,
    })
}

fn bench_user(email: String) -> User {
    User {
        id: Uuid::nil(),
        email,
        // No password: benchmark sessions are issued here, never through login.
        password: String::new(),
        role: ROLE_USER.to_string(),
        email_verified_at: Some(chrono::Utc::now().to_rfc3339()),
        google_linked_at: None,
        disabled_at: None,
        storage_quota_bytes: None,
        first_name: Some("Bench".to_string()),
        last_name: None,
        display_name: None,
        phone: None,
        avatar: None,
        created_at: None,
        updated_at: None,
        created_user_id: None,
        updated_user_id: None,
        password_reset_tokens: toasty::Deferred::default(),
        refresh_tokens: toasty::Deferred::default(),
    }
}

fn string_arg<'a>(args: &'a [String], name: &str) -> Option<&'a str> {
    args.iter()
        .position(|arg| arg == name)
        .and_then(|index| args.get(index + 1))
        .map(String::as_str)
}

fn number_arg(args: &[String], name: &str, default: usize) -> Result<usize, RunbookError> {
    match string_arg(args, name) {
        None => Ok(default),
        Some(value) => value
            .parse()
            .map_err(|_| RunbookError::bad_request(format!("{name} must be a number"))),
    }
}
