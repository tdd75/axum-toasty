use std::collections::{HashSet, VecDeque};

use futures::StreamExt;
use rust_i18n::t;
use serde::Serialize;
use serde_json::json;
use toasty::Db;
use uuid::Uuid;

use crate::{
    config::setting::MessageType,
    constant::{UPLOAD_STATUS_ATTACHED, UploadKind},
    core::{
        r#async::{
            TaskType,
            messaging::MessageProducer,
            progress::{ProgressReporter, TaskCancelled},
            publish_task,
        },
        context::Context,
        db::instrumented::InstrumentedDb,
    },
    dto::drive_dto::DriveDirection,
    model::{folder::Folder, upload::Upload, user::User},
    repository::{drive_account_repository, folder_repository, upload_repository, user_repository},
    service::{
        drive_service::{self, Credentials},
        upload_service,
    },
    util::{
        google::drive::{AccessRevoked, DriveClient, DriveEndpoints, DriveFile},
        storage::Storage,
    },
};

const DRIVE_ROOT: &str = "root";

/// What to copy: one folder, with everything inside it, into a folder on the other side.
pub struct DriveTransfer {
    pub user_id: Uuid,
    pub direction: DriveDirection,
    /// My Drive when absent.
    pub drive_folder_id: Option<String>,
    /// The app's top level when absent.
    pub folder_id: Option<Uuid>,
}

#[derive(Debug, Default, Serialize)]
pub struct TransferSummary {
    pub copied: usize,
    /// Files the destination already had with the same name and size.
    pub existing: usize,
    /// Files left out because they are too large or over the user's quota.
    pub skipped: usize,
}

#[derive(Debug)]
struct FolderMissing;

impl std::fmt::Display for FolderMissing {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Transfer folder no longer exists")
    }
}

impl std::error::Error for FolderMissing {}

/// Copies a folder between the app and Google Drive, reporting progress as it goes.
/// A picked source folder is copied as a subfolder of the destination, while a top-level
/// source copies its contents. Folders with the same name are merged and files the
/// destination already has are left alone, so running it again only copies what is new.
#[allow(clippy::too_many_arguments)]
pub async fn transfer_drive(
    db: Db,
    storage: &Storage,
    producer: &dyn MessageProducer,
    reporter: &ProgressReporter<'_>,
    endpoints: &DriveEndpoints,
    credentials: &Credentials,
    transfer: DriveTransfer,
    locale: &str,
) -> eyre::Result<()> {
    reporter
        .report(0, t!("drive.transfer.started", locale = locale).to_string())
        .await?;
    let copier = Copier::new(
        db,
        storage,
        producer,
        reporter,
        endpoints,
        credentials,
        transfer.user_id,
        locale,
    )
    .await;
    let (result, summary) = match copier {
        Ok(mut copier) => {
            let result = match transfer.direction {
                DriveDirection::FromDrive => {
                    copier
                        .copy_from_drive(transfer.drive_folder_id, transfer.folder_id)
                        .await
                }
                DriveDirection::ToDrive => {
                    copier
                        .copy_to_drive(transfer.folder_id, transfer.drive_folder_id)
                        .await
                }
            };
            (result, copier.summary)
        }
        Err(error) => (Err(error), TransferSummary::default()),
    };
    match result {
        Ok(()) => {
            reporter
                .complete(
                    t!(
                        "drive.transfer.done",
                        locale = locale,
                        copied = summary.copied,
                        existing = summary.existing,
                        skipped = summary.skipped
                    )
                    .to_string(),
                    json!(summary),
                )
                .await
        }
        Err(error) if error.downcast_ref::<TaskCancelled>().is_some() => {
            reporter
                .complete(
                    t!(
                        "drive.transfer.cancelled",
                        locale = locale,
                        copied = summary.copied
                    )
                    .to_string(),
                    json!(summary),
                )
                .await
        }
        Err(error) if error.downcast_ref::<AccessRevoked>().is_some() => {
            reporter
                .fail(t!("drive.reconnect", locale = locale).to_string())
                .await
        }
        Err(error) if error.downcast_ref::<FolderMissing>().is_some() => {
            reporter
                .fail(t!("drive.transfer.folder_missing", locale = locale).to_string())
                .await
        }
        Err(error) => {
            reporter
                .fail(t!("drive.transfer.failed", locale = locale).to_string())
                .await?;
            Err(error)
        }
    }
}

struct Copier<'a> {
    db: Db,
    storage: &'a Storage,
    producer: &'a dyn MessageProducer,
    reporter: &'a ProgressReporter<'a>,
    locale: &'a str,
    client: DriveClient,
    user: User,
    folders: Vec<Folder>,
    files: Vec<Upload>,
    done: usize,
    summary: TransferSummary,
}

impl<'a> Copier<'a> {
    #[allow(clippy::too_many_arguments)]
    async fn new(
        db: Db,
        storage: &'a Storage,
        producer: &'a dyn MessageProducer,
        reporter: &'a ProgressReporter<'a>,
        endpoints: &DriveEndpoints,
        credentials: &Credentials,
        user_id: Uuid,
        locale: &'a str,
    ) -> eyre::Result<Self> {
        let context =
            Context::builder(InstrumentedDb::from(db.clone()).begin_transaction().await?).build();
        let user = user_repository::find_by_id(&context, user_id)
            .await?
            .ok_or_else(|| eyre::eyre!("User {user_id} not found"))?;
        let account = drive_account_repository::find_by_user(&context, user_id)
            .await?
            .ok_or_else(|| eyre::eyre!("User {user_id} has no Drive connection"))?;
        let folders = folder_repository::find_by_user(&context, user_id).await?;
        let files = upload_repository::find_by_user(&context, user_id)
            .await?
            .into_iter()
            .filter(|upload| {
                upload.kind == UploadKind::File.as_ref() && upload.status == UPLOAD_STATUS_ATTACHED
            })
            .collect();
        context.commit().await?;
        let client = drive_service::client(endpoints, credentials, &account).await?;
        Ok(Self {
            db,
            storage,
            producer,
            reporter,
            locale,
            client,
            user,
            folders,
            files,
            done: 0,
            summary: TransferSummary::default(),
        })
    }

    async fn copy_from_drive(
        &mut self,
        source: Option<String>,
        target: Option<Uuid>,
    ) -> eyre::Result<()> {
        self.check_local_folder(target)?;
        let mut queue = VecDeque::new();
        match source.filter(|id| id != DRIVE_ROOT) {
            Some(id) => {
                let folder = self.drive_folder(&id).await?;
                let local = self.local_folder(&folder.name, target).await?;
                queue.push_back((folder.id, Some(local)));
            }
            None => queue.push_back((DRIVE_ROOT.to_string(), target)),
        }
        while let Some((drive_id, local)) = queue.pop_front() {
            for item in self.client.children(&drive_id).await? {
                if item.is_folder() {
                    let id = self.local_folder(&item.name, local).await?;
                    queue.push_back((item.id, Some(id)));
                } else if !item.is_native() {
                    self.download(&item, local).await?;
                }
            }
            self.progress(queue.len()).await?;
        }
        Ok(())
    }

    async fn copy_to_drive(
        &mut self,
        source: Option<Uuid>,
        target: Option<String>,
    ) -> eyre::Result<()> {
        let target = match target.filter(|id| id != DRIVE_ROOT) {
            Some(id) => self.drive_folder(&id).await?.id,
            None => DRIVE_ROOT.to_string(),
        };
        let mut queue = VecDeque::new();
        match source {
            Some(id) => {
                self.check_local_folder(Some(id))?;
                let name = self
                    .folders
                    .iter()
                    .find(|folder| folder.id == id)
                    .map(|folder| folder.name.clone())
                    .unwrap_or_default();
                let existing = self.client.children(&target).await?;
                let drive_id = self.remote_folder(&existing, &name, &target).await?;
                queue.push_back((Some(id), drive_id));
            }
            None => queue.push_back((None, target)),
        }
        while let Some((local, drive_id)) = queue.pop_front() {
            let existing = self.client.children(&drive_id).await?;
            let subfolders: Vec<Folder> = self
                .folders
                .iter()
                .filter(|folder| folder.parent_id == local)
                .cloned()
                .collect();
            for folder in subfolders {
                let id = self
                    .remote_folder(&existing, &folder.name, &drive_id)
                    .await?;
                queue.push_back((Some(folder.id), id));
            }
            let files: Vec<Upload> = self
                .files
                .iter()
                .filter(|upload| upload.folder_id == local)
                .cloned()
                .collect();
            for upload in files {
                let name = display_name(&upload);
                if existing.iter().any(|item| {
                    !item.is_folder() && item.name == name && item.size_bytes() == upload.size
                }) {
                    self.summary.existing += 1;
                    continue;
                }
                self.upload(&upload, &name, &drive_id).await?;
            }
            self.progress(queue.len()).await?;
        }
        Ok(())
    }

    fn check_local_folder(&self, id: Option<Uuid>) -> eyre::Result<()> {
        match id {
            Some(id) if !self.folders.iter().any(|folder| folder.id == id) => {
                Err(eyre::Report::new(FolderMissing))
            }
            _ => Ok(()),
        }
    }

    async fn drive_folder(&self, id: &str) -> eyre::Result<DriveFile> {
        self.client
            .file(id)
            .await?
            .filter(|item| item.is_folder() && !item.trashed)
            .ok_or_else(|| eyre::Report::new(FolderMissing))
    }

    /// The app folder with this name under `parent`, created when missing.
    async fn local_folder(&mut self, name: &str, parent: Option<Uuid>) -> eyre::Result<Uuid> {
        if let Some(folder) = self
            .folders
            .iter()
            .find(|folder| folder.parent_id == parent && folder.name == name)
        {
            return Ok(folder.id);
        }
        let context = self.context().await?;
        let folder = folder_repository::create(
            &context,
            Folder {
                user_id: self.user.id,
                parent_id: parent,
                name: name.to_string(),
                ..Default::default()
            },
        )
        .await?;
        context.commit().await?;
        let id = folder.id;
        self.folders.push(folder);
        Ok(id)
    }

    /// The Drive folder with this name among `existing`, created under `parent` when missing.
    async fn remote_folder(
        &self,
        existing: &[DriveFile],
        name: &str,
        parent: &str,
    ) -> eyre::Result<String> {
        if let Some(item) = existing
            .iter()
            .find(|item| item.is_folder() && item.name == name)
        {
            return Ok(item.id.clone());
        }
        Ok(self.client.create_folder(name, parent).await?.id)
    }

    async fn download(&mut self, item: &DriveFile, parent: Option<Uuid>) -> eyre::Result<()> {
        self.reporter.ensure_running().await?;
        let size = item.size_bytes();
        if self.files.iter().any(|upload| {
            upload.folder_id == parent && display_name(upload) == item.name && upload.size == size
        }) {
            self.summary.existing += 1;
            return Ok(());
        }

        let context = self.context().await?;
        let accepted = upload_service::validate(
            &context,
            UploadKind::File,
            &item.mime_type,
            size as u64,
            Some(&item.name),
        );
        let extension = match accepted {
            Ok(extension)
                if upload_service::check_quota(
                    &context,
                    &self.user,
                    UploadKind::File,
                    size as u64,
                )
                .await
                .is_ok() =>
            {
                extension
            }
            _ => {
                context.rollback().await?;
                self.summary.skipped += 1;
                return Ok(());
            }
        };
        context.rollback().await?;

        let object_key = format!(
            "{}/{}/{}.{}",
            UploadKind::File.as_ref(),
            self.user.id,
            Uuid::new_v4(),
            extension
        );
        let written = self.copy_to_storage(item, &object_key).await?;
        let taken: HashSet<String> = self
            .files
            .iter()
            .filter(|upload| upload.folder_id == parent)
            .map(display_name)
            .collect();
        let context = self.context().await?;
        let upload = upload_repository::create(
            &context,
            Upload {
                user_id: self.user.id,
                kind: UploadKind::File.as_ref().to_string(),
                object_key,
                folder_id: parent,
                name: Some(upload_service::unique_name(&item.name, &taken)),
                content_type: item.mime_type.clone(),
                size: written,
                status: UPLOAD_STATUS_ATTACHED.to_string(),
                ..Default::default()
            },
        )
        .await?;
        context.commit().await?;
        self.queue_thumbnail(upload.id).await;
        self.files.push(upload);
        self.summary.copied += 1;
        Ok(())
    }

    /// Streams a Drive file into storage and returns the bytes written.
    async fn copy_to_storage(&self, item: &DriveFile, object_key: &str) -> eyre::Result<i64> {
        let response = self.client.download(&item.id).await?;
        let mut writer = self.storage.writer(object_key, &item.mime_type).await?;
        let mut stream = response.bytes_stream();
        let mut written = 0i64;
        while let Some(chunk) = stream.next().await {
            let chunk = chunk?;
            written += chunk.len() as i64;
            writer.write(chunk).await?;
        }
        writer.close().await?;
        Ok(written)
    }

    async fn upload(
        &mut self,
        upload: &Upload,
        name: &str,
        drive_parent: &str,
    ) -> eyre::Result<()> {
        self.reporter.ensure_running().await?;
        let stream = self.storage.read_stream(&upload.object_key).await?;
        self.client
            .upload(
                name,
                drive_parent,
                &upload.content_type,
                upload.size.max(0) as u64,
                reqwest::Body::wrap_stream(stream),
            )
            .await?;
        self.summary.copied += 1;
        Ok(())
    }

    async fn progress(&mut self, remaining: usize) -> eyre::Result<()> {
        self.done += 1;
        let percent = (self.done * 95 / (self.done + remaining)).min(95) as u8;
        self.reporter
            .report(
                percent,
                t!(
                    "drive.transfer.progress",
                    locale = self.locale,
                    copied = self.summary.copied
                )
                .to_string(),
            )
            .await
    }

    async fn context(&self) -> eyre::Result<Context> {
        let txn = InstrumentedDb::from(self.db.clone())
            .begin_transaction()
            .await?;
        Ok(Context::builder(txn)
            .user(self.user.clone())
            .storage(self.storage.clone())
            .locale(self.locale)
            .build())
    }

    // Thumbnails are optional, so a failed publish only skips them.
    async fn queue_thumbnail(&self, upload_id: Uuid) {
        if let Err(error) = publish_task(
            self.producer,
            TaskType::GenerateThumbnail { upload_id },
            Some(MessageType::Tasks.as_ref()),
        )
        .await
        {
            tracing::warn!("Failed to queue thumbnail for upload {upload_id}: {error}");
        }
    }
}

fn display_name(upload: &Upload) -> String {
    upload.name.clone().unwrap_or_else(|| {
        upload
            .object_key
            .rsplit('/')
            .next()
            .unwrap_or_default()
            .to_string()
    })
}
