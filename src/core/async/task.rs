use std::sync::Arc;

use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use toasty::Db;
use tracing::{error, info};

use crate::{
    core::r#async::messaging::{MessageProducer, TaskHandler},
    dto::{drive_dto::DriveDirection, file_dto::CoverScope},
    service::drive_service,
    task::{
        auth_task, backup_task, cover_task,
        drive_task::{self, DriveTransfer},
        file_task, upload_task, user_task,
    },
    util::{cover_search::CoverSearch, google_drive::DriveEndpoints},
    util::{mailer::Mailer, storage::Storage},
};

use super::{TaskEvent, progress::ProgressReporter};
use crate::config::setting::Setting;

/// Application-specific task types that can be processed by the worker
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum TaskType {
    /// Send email notification
    SendEmail {
        to: String,
        subject: String,
        text_body: Option<String>,
        html_body: Option<String>,
    },

    /// Clean up expired data
    CleanupExpiredToken,

    /// Process user registration
    ProcessUserRegistration {
        user_id: i32,
        #[serde(default)]
        locale: String,
    },

    /// Remove uploads that were never attached
    CleanupPendingUploads,

    /// Dump the database to the backup bucket
    BackupDatabase,

    /// Store a small preview of an uploaded image
    GenerateThumbnail { upload_id: i32 },

    /// Copy a folder between the app and Google Drive, reporting progress over WebSocket
    TransferDrive {
        task_id: String,
        user_id: i32,
        locale: String,
        direction: DriveDirection,
        drive_folder_id: Option<String>,
        folder_id: Option<i32>,
    },

    /// Find covers for a user's songs, reporting progress over WebSocket
    FindCovers {
        task_id: String,
        user_id: i32,
        locale: String,
        scope: CoverScope,
        file_ids: Vec<i32>,
    },

    /// Zip a user's files, reporting progress over WebSocket
    ExportFiles {
        task_id: String,
        user_id: i32,
        file_ids: Vec<i32>,
        locale: String,
    },
}

/// Concrete task handler implementation for processing different types of tasks
/// This handler does not contain business logic, it only delegates to tasks in modules
pub struct ConcreteTaskHandler {
    db: Db,
    producer: Arc<Box<dyn MessageProducer>>,
    mailer: Option<Arc<dyn Mailer>>,
    storage: Option<Storage>,
}

impl ConcreteTaskHandler {
    pub fn new(
        db: Db,
        producer: Arc<Box<dyn MessageProducer>>,
        mailer: Option<Arc<dyn Mailer>>,
        storage: Option<Storage>,
    ) -> eyre::Result<Self> {
        Ok(Self {
            db,
            producer,
            mailer,
            storage,
        })
    }
}

#[async_trait]
impl TaskHandler<TaskType> for ConcreteTaskHandler {
    /// Process a task event
    async fn handle_task(&self, event: &TaskEvent) -> eyre::Result<()> {
        info!(
            "Processing task {} of type {:?}",
            event.id,
            std::mem::discriminant(&event.task)
        );

        let result = match &event.task {
            TaskType::SendEmail {
                to,
                subject,
                text_body,
                html_body,
            } => self
                .mailer
                .as_ref()
                .ok_or_else(|| eyre::eyre!("Mailer not configured"))?
                .send(
                    to,
                    subject,
                    text_body.as_deref().unwrap_or_default(),
                    html_body.as_deref().unwrap_or_default(),
                )
                .await
                .map_err(|e| eyre::eyre!("Failed to send email to {}: {}", to, e)),

            TaskType::CleanupExpiredToken => auth_task::clean_expired_tokens(self.db.clone()).await,

            TaskType::BackupDatabase => backup_task::backup_database().await,

            TaskType::CleanupPendingUploads => match &self.storage {
                Some(storage) => upload_task::clean_pending_uploads(self.db.clone(), storage).await,
                None => Ok(()),
            },

            TaskType::GenerateThumbnail { upload_id } => match &self.storage {
                Some(storage) => {
                    file_task::generate_thumbnail(self.db.clone(), storage, *upload_id).await
                }
                None => Ok(()),
            },

            TaskType::ExportFiles {
                task_id,
                user_id,
                file_ids,
                locale,
            } => {
                let storage = self
                    .storage
                    .as_ref()
                    .ok_or_else(|| eyre::eyre!("Storage not configured"))?;
                let reporter = ProgressReporter::new(
                    self.producer.as_ref().as_ref(),
                    Some(Setting::new().redis_url),
                    task_id.clone(),
                    *user_id,
                );
                file_task::export_files(
                    self.db.clone(),
                    storage,
                    self.producer.as_ref().as_ref(),
                    &reporter,
                    task_id,
                    *user_id,
                    file_ids,
                    locale,
                )
                .await
            }

            TaskType::TransferDrive {
                task_id,
                user_id,
                locale,
                direction,
                drive_folder_id,
                folder_id,
            } => {
                let storage = self
                    .storage
                    .as_ref()
                    .ok_or_else(|| eyre::eyre!("Storage not configured"))?;
                let credentials = drive_service::credentials(&Setting::new())
                    .ok_or_else(|| eyre::eyre!("Google credentials not configured"))?;
                let reporter = ProgressReporter::new(
                    self.producer.as_ref().as_ref(),
                    Some(Setting::new().redis_url),
                    task_id.clone(),
                    *user_id,
                );
                drive_task::transfer_drive(
                    self.db.clone(),
                    storage,
                    self.producer.as_ref().as_ref(),
                    &reporter,
                    &DriveEndpoints::from_setting(&Setting::new()),
                    &credentials,
                    DriveTransfer {
                        user_id: *user_id,
                        direction: *direction,
                        drive_folder_id: drive_folder_id.clone(),
                        folder_id: *folder_id,
                    },
                    locale,
                )
                .await
            }

            TaskType::FindCovers {
                task_id,
                user_id,
                locale,
                scope,
                file_ids,
            } => {
                let storage = self
                    .storage
                    .as_ref()
                    .ok_or_else(|| eyre::eyre!("Storage not configured"))?;
                let reporter = ProgressReporter::new(
                    self.producer.as_ref().as_ref(),
                    Some(Setting::new().redis_url),
                    task_id.clone(),
                    *user_id,
                );
                cover_task::find_covers(
                    self.db.clone(),
                    storage,
                    &reporter,
                    &CoverSearch::default(),
                    *user_id,
                    *scope,
                    file_ids,
                    locale,
                )
                .await
            }

            TaskType::ProcessUserRegistration { user_id, locale } => {
                user_task::send_welcome_email(
                    self.db.clone(),
                    self.producer.as_ref().as_ref(),
                    *user_id,
                    locale,
                )
                .await
            }
        };

        match result {
            Ok(_) => {
                info!("Successfully processed task {}", event.id);
                Ok(())
            }
            Err(e) => {
                error!("Failed to process task {}: {}", event.id, e);
                Err(e)
            }
        }
    }
}
