use async_trait::async_trait;

use crate::{
    config::setting::Setting,
    constant::UploadKind,
    core::context::Context,
    repository::upload_repository,
    task::file_task,
    util::{
        media::{storyboard, thumbnail},
        storage::Storage,
    },
};

use super::{Runbook, RunbookError, RunbookExecutionResult, RunbookMetadata};

const RUNBOOK_NAME: &str = "generate-thumbnails";

pub struct GenerateThumbnails;

#[async_trait]
impl Runbook for GenerateThumbnails {
    fn metadata(&self) -> RunbookMetadata {
        RunbookMetadata {
            name: RUNBOOK_NAME,
            description: "Create missing thumbnails for stored images and EPUB books, and storyboards for videos",
            usage: "runbook run generate-thumbnails",
        }
    }

    async fn run(
        &self,
        setting: &Setting,
        context: &Context,
        _args: &[String],
    ) -> Result<RunbookExecutionResult, RunbookError> {
        // The context's storage when it has one, else the configured bucket.
        let storage = match &context.storage {
            Some(storage) => storage.clone(),
            None => {
                let s3 = setting.s3.as_ref().ok_or_else(|| {
                    RunbookError::service_unavailable("Storage is not configured")
                })?;
                Storage::s3(s3).map_err(RunbookError::internal_error)?
            }
        };
        generate_thumbnails(context, &storage).await
    }
}

async fn generate_thumbnails(
    context: &Context,
    storage: &Storage,
) -> Result<RunbookExecutionResult, RunbookError> {
    let uploads =
        upload_repository::find_attached_without_thumbnail(context, UploadKind::File.as_ref())
            .await
            .map_err(RunbookError::internal_error)?;

    let mut created = 0;
    for upload in uploads {
        if !thumbnail::supports(&upload.content_type, upload.name.as_deref()) {
            continue;
        }
        match file_task::store_thumbnail(storage, &upload).await {
            Ok(Some(key)) => {
                upload_repository::update_thumbnail(context, upload, &key)
                    .await
                    .map_err(RunbookError::internal_error)?;
                created += 1;
            }
            Ok(None) => {}
            Err(error) => tracing::warn!("Thumbnail failed for upload {}: {}", upload.id, error),
        }
    }

    let uploads =
        upload_repository::find_attached_without_storyboard(context, UploadKind::File.as_ref())
            .await
            .map_err(RunbookError::internal_error)?;
    let mut storyboards = 0;
    for upload in uploads {
        if !storyboard::supports(&upload.content_type) {
            continue;
        }
        match file_task::store_storyboard(storage, &upload).await {
            Ok(Some(key)) => {
                upload_repository::update_storyboard(context, upload, &key)
                    .await
                    .map_err(RunbookError::internal_error)?;
                storyboards += 1;
            }
            Ok(None) => {}
            Err(error) => tracing::warn!("Storyboard failed for upload {}: {}", upload.id, error),
        }
    }

    Ok(RunbookExecutionResult::new(
        RUNBOOK_NAME,
        format!("Created {created} thumbnail(s) and {storyboards} storyboard(s)"),
    ))
}
