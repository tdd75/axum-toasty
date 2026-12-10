use futures::{StreamExt, stream};
use rust_i18n::t;
use serde::Serialize;
use serde_json::json;
use toasty::Db;

use crate::{
    constant::{THUMBNAIL_MAX_SOURCE_BYTES, UploadKind},
    core::{
        r#async::progress::ProgressReporter,
        context::Context,
        db::{instrumented::InstrumentedDb, ordering::SortOrder},
    },
    dto::file_dto::{CoverScope, FileDTO, MediaKind},
    model::upload::Upload,
    repository::upload_repository::{self, UploadOrderByField},
    service::{cover_service, upload_service},
    util::{
        cover_search::{self, CoverSearch},
        storage::Storage,
        thumbnail,
    },
};

#[derive(Debug, Default, Serialize)]
pub struct CoverSummary {
    pub updated: usize,
    pub not_found: usize,
    pub failed: usize,
    pub cancelled: bool,
}

const CONCURRENT_SONGS: usize = 4;

enum Outcome {
    Updated(Box<FileDTO>),
    NotFound,
    Failed,
    Cancelled,
}

enum Found {
    Cover(Vec<u8>),
    Nothing,
}

/// Gives songs a cover, taking embedded artwork first and otherwise the best online match
/// for their title and artist. Songs that can't be matched closely enough are left alone.
#[allow(clippy::too_many_arguments)]
pub async fn find_covers(
    db: Db,
    storage: &Storage,
    reporter: &ProgressReporter<'_>,
    search: &CoverSearch,
    user_id: i32,
    scope: CoverScope,
    file_ids: &[i32],
    locale: &str,
) -> eyre::Result<()> {
    reporter
        .report(
            0,
            t!("file.cover.find.started", locale = locale).to_string(),
        )
        .await?;
    match run(
        &db, storage, reporter, search, user_id, scope, file_ids, locale,
    )
    .await
    {
        Ok(summary) if summary.cancelled => {
            reporter
                .complete(
                    t!(
                        "file.cover.find.cancelled",
                        locale = locale,
                        updated = summary.updated
                    )
                    .to_string(),
                    json!(summary),
                )
                .await
        }
        Ok(summary) => {
            reporter
                .complete(
                    t!(
                        "file.cover.find.done",
                        locale = locale,
                        updated = summary.updated,
                        not_found = summary.not_found,
                        failed = summary.failed
                    )
                    .to_string(),
                    json!(summary),
                )
                .await
        }
        Err(error) => {
            reporter
                .fail(t!("file.cover.find.failed", locale = locale).to_string())
                .await?;
            Err(error)
        }
    }
}

#[allow(clippy::too_many_arguments)]
async fn run(
    db: &Db,
    storage: &Storage,
    reporter: &ProgressReporter<'_>,
    search: &CoverSearch,
    user_id: i32,
    scope: CoverScope,
    file_ids: &[i32],
    locale: &str,
) -> eyre::Result<CoverSummary> {
    let context = context(db, storage, locale).await?;
    // Same order as the music list, so covers fill in from the top.
    let (songs, _) = upload_repository::search_by_user(
        &context,
        user_id,
        UploadKind::File.as_ref(),
        None,
        None,
        None,
        Some(MediaKind::Audio.content_type_prefixes()),
        &[(UploadOrderByField::Name, SortOrder::Asc)],
        None,
        None,
    )
    .await?;
    let songs: Vec<Upload> = songs
        .into_iter()
        .filter(|upload| match scope {
            CoverScope::All => true,
            CoverScope::Missing => upload.thumbnail_key.is_none(),
            CoverScope::Selected => file_ids.contains(&upload.id),
        })
        .collect();
    context.commit().await?;

    let total = songs.len();
    let mut summary = CoverSummary::default();
    // A few songs are worked on at once; results still come back, and are reported, in list order.
    let mut results = stream::iter(songs)
        .map(|song| async move {
            if reporter.ensure_running().await.is_err() {
                return Outcome::Cancelled;
            }
            let id = song.id;
            match find(storage, search, &song).await {
                Ok(Found::Cover(bytes)) => match save(db, storage, locale, song, bytes).await {
                    Ok(Some(file)) => Outcome::Updated(Box::new(file)),
                    Ok(None) => Outcome::NotFound,
                    Err(error) => {
                        tracing::warn!("Could not save a cover for file {id}: {error}");
                        Outcome::Failed
                    }
                },
                Ok(Found::Nothing) => Outcome::NotFound,
                Err(error) => {
                    tracing::warn!("Could not find a cover for file {id}: {error}");
                    Outcome::Failed
                }
            }
        })
        .buffered(CONCURRENT_SONGS);
    let mut index = 0;
    while let Some(outcome) = results.next().await {
        let updated = match outcome {
            Outcome::Cancelled => {
                summary.cancelled = true;
                break;
            }
            Outcome::Updated(file) => {
                summary.updated += 1;
                Some(file)
            }
            Outcome::NotFound => {
                summary.not_found += 1;
                None
            }
            Outcome::Failed => {
                summary.failed += 1;
                None
            }
        };
        index += 1;
        let percent = (index * 99 / total.max(1)) as u8;
        let message = t!(
            "file.cover.find.progress",
            locale = locale,
            done = index,
            total = total
        )
        .to_string();
        match updated {
            Some(file) => {
                reporter
                    .report_with(percent, message, json!({ "file": file }))
                    .await?
            }
            None => reporter.report(percent, message).await?,
        }
    }
    Ok(summary)
}

async fn find(storage: &Storage, search: &CoverSearch, song: &Upload) -> eyre::Result<Found> {
    let bytes = if song.size <= THUMBNAIL_MAX_SOURCE_BYTES {
        Some(storage.read(&song.object_key).await?)
    } else {
        None
    };
    let name = song.name.clone().unwrap_or_default();
    let info =
        tokio::task::spawn_blocking(move || cover_search::track_info(bytes.as_deref(), &name))
            .await?;
    if let Some(picture) = info.picture.clone() {
        return Ok(Found::Cover(picture));
    }

    match search.find(&info).await? {
        Some(url) => Ok(Found::Cover(search.download(&url).await?)),
        None => Ok(Found::Nothing),
    }
}

/// Renders and stores the cover; `None` when the picture can't be decoded.
async fn save(
    db: &Db,
    storage: &Storage,
    locale: &str,
    song: Upload,
    bytes: Vec<u8>,
) -> eyre::Result<Option<FileDTO>> {
    let rendered = tokio::task::spawn_blocking(move || thumbnail::render_cover(&bytes)).await?;
    let Ok(rendered) = rendered else {
        return Ok(None);
    };
    let context = context(db, storage, locale).await?;
    let file = cover_service::save(&context, song, rendered)
        .await
        .map_err(|error| eyre::eyre!(error.message))?;
    let file = upload_service::file_dto(&context, file)
        .await
        .map_err(|error| eyre::eyre!(error.message))?;
    context.commit().await?;
    Ok(Some(file))
}

async fn context(db: &Db, storage: &Storage, locale: &str) -> eyre::Result<Context> {
    let txn = InstrumentedDb::from(db.clone()).begin_transaction().await?;
    Ok(Context::builder(txn)
        .storage(storage.clone())
        .locale(locale)
        .build())
}
