//! Local desktop actions for saving, recovering and preparing original passages.

use std::{
    collections::HashMap,
    fs,
    path::{Path, PathBuf},
    sync::{Arc, OnceLock},
    time::{SystemTime, UNIX_EPOCH},
};

use echo_catalog::{
    Catalog, CatalogError, CatalogErrorKind, PassageBookmark, PassageOriginal,
    append_passage_to_queue, clear_passage_queue_resume, delete_passage_bookmark,
    delete_passage_queue, initialize_passage_bookmarks, list_passage_bookmarks,
    list_passage_queues, move_passage_in_queue, passage_bookmark, passage_original,
    passage_queue_resume, relocate_passage_original, remove_passage_from_queue,
    save_passage_bookmark, save_passage_queue, save_passage_queue_resume,
};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::session::LibrarySession;

#[derive(Debug)]
pub struct PassageLibrary {
    catalog: Arc<Catalog>,
    initialized: OnceLock<()>,
}

#[derive(Deserialize)]
#[serde(
    tag = "action",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
enum Request {
    Source {
        asset_id: String,
    },
    List {
        queue_id: Option<i64>,
    },
    SaveBookmark {
        asset_id: String,
        expected_hash: String,
        label: String,
        start_millis: i64,
        end_millis: i64,
        queue_id: Option<i64>,
    },
    SaveQueue {
        queue_id: Option<i64>,
        name: String,
    },
    AddToQueue {
        queue_id: i64,
        bookmark_id: i64,
    },
    Move {
        queue_id: i64,
        bookmark_id: i64,
        earlier: bool,
    },
    RemoveFromQueue {
        queue_id: i64,
        bookmark_id: i64,
    },
    DeleteBookmark {
        bookmark_id: i64,
    },
    DeleteQueue {
        queue_id: i64,
    },
    Prepare {
        selection: PlaybackSelection,
    },
    Relocate {
        bookmark_id: i64,
        path: PathBuf,
    },
}

#[derive(Deserialize)]
#[serde(tag = "kind", content = "id", rename_all = "camelCase")]
enum PlaybackSelection {
    Bookmark(i64),
    Queue(i64),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct FileStamp {
    bytes: u64,
    modified: SystemTime,
    #[cfg(unix)]
    identity: (u64, u64, i64, i64),
    #[cfg(not(unix))]
    created: Option<SystemTime>,
}

impl FileStamp {
    fn read(path: &Path) -> Result<Self, &'static str> {
        #[cfg(unix)]
        use std::os::unix::fs::MetadataExt;

        let metadata = fs::metadata(path).map_err(|_| "missing")?;
        if !metadata.is_file() {
            return Err("missing");
        }
        Ok(Self {
            bytes: metadata.len(),
            modified: metadata.modified().map_err(|_| "missing")?,
            #[cfg(unix)]
            identity: (
                metadata.dev(),
                metadata.ino(),
                metadata.ctime(),
                metadata.ctime_nsec(),
            ),
            #[cfg(not(unix))]
            created: metadata.created().ok(),
        })
    }

    fn token(self) -> String {
        let modified = epoch_nanos(self.modified);
        #[cfg(unix)]
        {
            let (device, inode, changed, changed_nanos) = self.identity;
            format!(
                "{}:{modified}:{device}:{inode}:{changed}:{changed_nanos}",
                self.bytes
            )
        }
        #[cfg(not(unix))]
        {
            let created = self
                .created
                .map_or_else(String::new, |value| epoch_nanos(value).to_string());
            format!("{}:{modified}:{created}", self.bytes)
        }
    }
}

fn epoch_nanos(time: SystemTime) -> i128 {
    fn nanos(duration: std::time::Duration) -> i128 {
        i128::from(duration.as_secs()) * 1_000_000_000 + i128::from(duration.subsec_nanos())
    }
    time.duration_since(UNIX_EPOCH)
        .map_or_else(|before| -nanos(before.duration()), nanos)
}

/// Revalidates the preflight file snapshot without hashing the recording again.
pub fn passage_file_matches(path: &str, token: &str) -> bool {
    FileStamp::read(Path::new(path)).is_ok_and(|current| current.token() == token)
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct BookmarkRow {
    id: i64,
    label: String,
    original_name: String,
    source_id: Option<String>,
    start_millis: i64,
    end_millis: i64,
    status: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    playback: Option<Playback>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Playback {
    path: String,
    file_stamp: String,
}

impl LibrarySession {
    pub fn session_passage_library(&self) -> Box<PassageLibrary> {
        Box::new(PassageLibrary {
            catalog: Arc::clone(&self.catalog),
            initialized: OnceLock::new(),
        })
    }
}

impl PassageLibrary {
    pub fn passage_queue_checkpoint(&self, queue: i64, bookmark: i64, source_millis: i64) -> bool {
        self.ensure_initialized()
            .and_then(|()| {
                self.catalog.with_transaction(|tx| {
                    if bookmark == 0 {
                        clear_passage_queue_resume(tx, queue)
                    } else {
                        save_passage_queue_resume(tx, queue, bookmark, source_millis)
                    }
                })
            })
            .is_ok()
    }

    pub fn passage_library_request(&self, raw: &str) -> String {
        let Ok(request) = serde_json::from_str::<Request>(raw) else {
            return json!({"error": "invalid_request"}).to_string();
        };
        match self.request(request) {
            Ok(value) => value.to_string(),
            Err(error) if error.kind == CatalogErrorKind::Constraint => {
                json!({"error": error.message}).to_string()
            }
            Err(_) => json!({"error": "catalog"}).to_string(),
        }
    }

    fn ensure_initialized(&self) -> Result<(), CatalogError> {
        if self.initialized.get().is_none() {
            self.catalog
                .with_transaction(initialize_passage_bookmarks)?;
            let _ = self.initialized.set(());
        }
        Ok(())
    }

    fn request(&self, request: Request) -> Result<Value, CatalogError> {
        self.ensure_initialized()?;
        match request {
            Request::Prepare { selection } => self.prepare(selection),
            Request::Relocate { bookmark_id, path } => self.relocate(bookmark_id, &path),
            request => self.catalog.with_transaction(|tx| apply(tx, request)),
        }
    }

    fn prepare(&self, selection: PlaybackSelection) -> Result<Value, CatalogError> {
        let (bookmarks, resume) =
            self.catalog
                .with_transaction(|tx| -> Result<_, CatalogError> {
                    match selection {
                        PlaybackSelection::Bookmark(id) => Ok((
                            vec![
                                passage_bookmark(tx, id)?
                                    .ok_or_else(|| rejected("entry_removed"))?,
                            ],
                            None,
                        )),
                        PlaybackSelection::Queue(id) => Ok((
                            list_passage_bookmarks(tx, Some(id))?,
                            passage_queue_resume(tx, id)?,
                        )),
                    }
                })?;
        // No catalog lock or GUI thread is held while hashing large recordings.
        // Several bookmarks on one recording share one verification in this pass.
        let mut verified = HashMap::new();
        let rows = bookmarks
            .into_iter()
            .map(|bookmark| {
                let mut row = BookmarkRow::summary(&bookmark);
                if let Some(source) = &bookmark.original
                    && row.status != "range"
                {
                    let stamp = verified.entry(source.id.clone()).or_insert_with(|| {
                        verified_stamp(Path::new(&source.path), &source.content_hash)
                            .map(FileStamp::token)
                    });
                    match stamp {
                        Ok(token) => {
                            row.status = "ready";
                            row.playback = Some(Playback {
                                path: source.path.clone(),
                                file_stamp: token.clone(),
                            });
                        }
                        Err(status) => row.status = status,
                    }
                }
                row
            })
            .collect::<Vec<_>>();
        Ok(json!({"bookmarks": rows, "resume": resume}))
    }

    fn relocate(&self, id: i64, path: &Path) -> Result<Value, CatalogError> {
        let original = self.catalog.with_transaction(|tx| {
            passage_bookmark(tx, id)?
                .and_then(|bookmark| bookmark.original)
                .ok_or_else(|| rejected("original_removed"))
        })?;
        let path = fs::canonicalize(path).map_err(|_| rejected("missing"))?;
        let stamp = verified_stamp(&path, &original.content_hash).map_err(rejected)?;
        let path_text = path.to_str().ok_or_else(|| rejected("missing"))?;
        self.catalog.with_transaction(|tx| {
            let current = passage_bookmark(tx, id)?.and_then(|bookmark| bookmark.original);
            if current.as_ref() != Some(&original) {
                return Err(rejected("original_moved"));
            }
            if FileStamp::read(&path).map_err(rejected)? != stamp {
                return Err(rejected("changed"));
            }
            relocate_passage_original(tx, &original, path_text)
        })?;
        Ok(json!({}))
    }
}

impl BookmarkRow {
    fn summary(bookmark: &PassageBookmark) -> Self {
        let status = match &bookmark.original {
            None => "removed",
            Some(source)
                if source
                    .duration_millis
                    .is_none_or(|length| bookmark.end_millis > length) =>
            {
                "range"
            }
            Some(source) if !source.present => "missing",
            Some(_) => "unchecked",
        };
        Self {
            id: bookmark.id,
            label: bookmark.label.clone(),
            original_name: bookmark.original_name.clone(),
            source_id: bookmark.original.as_ref().map(|source| source.id.clone()),
            start_millis: bookmark.start_millis,
            end_millis: bookmark.end_millis,
            status,
            playback: None,
        }
    }
}

fn apply(tx: &rusqlite::Transaction<'_>, request: Request) -> Result<Value, CatalogError> {
    match request {
        Request::Source { asset_id } => {
            let PassageOriginal {
                path,
                content_hash,
                duration_millis,
                ..
            } = passage_original(tx, &asset_id)?.ok_or_else(|| rejected("original_removed"))?;
            let Some(duration) = duration_millis.filter(|value| *value > 0) else {
                return Err(rejected("invalid_range"));
            };
            let file_name = Path::new(&path)
                .file_name()
                .and_then(|name| name.to_str())
                .unwrap_or(&path);
            Ok(json!({
                "name": file_name, "expectedHash": content_hash, "durationMillis": duration,
                "queues": list_passage_queues(tx)?,
            }))
        }
        Request::List { queue_id } => {
            let bookmarks = list_passage_bookmarks(tx, queue_id)?
                .iter()
                .map(BookmarkRow::summary)
                .collect::<Vec<_>>();
            let resume = queue_id
                .map(|id| passage_queue_resume(tx, id))
                .transpose()?
                .flatten();
            Ok(
                json!({"bookmarks": bookmarks, "queues": list_passage_queues(tx)?, "resume": resume}),
            )
        }
        Request::SaveBookmark {
            asset_id,
            expected_hash,
            label,
            start_millis,
            end_millis,
            queue_id,
        } => {
            let id = save_passage_bookmark(
                tx,
                &asset_id,
                &expected_hash,
                &label,
                (start_millis, end_millis),
                queue_id,
            )?;
            Ok(json!({"id": id}))
        }
        Request::SaveQueue { queue_id, name } => {
            Ok(json!({"id": save_passage_queue(tx, queue_id, &name)?}))
        }
        Request::AddToQueue {
            queue_id,
            bookmark_id,
        } => {
            append_passage_to_queue(tx, queue_id, bookmark_id)?;
            Ok(json!({}))
        }
        Request::Move {
            queue_id,
            bookmark_id,
            earlier,
        } => {
            move_passage_in_queue(tx, queue_id, bookmark_id, earlier)?;
            Ok(json!({}))
        }
        Request::RemoveFromQueue {
            queue_id,
            bookmark_id,
        } => {
            remove_passage_from_queue(tx, queue_id, bookmark_id)?;
            Ok(json!({}))
        }
        Request::DeleteBookmark { bookmark_id } => {
            delete_passage_bookmark(tx, bookmark_id)?;
            Ok(json!({}))
        }
        Request::DeleteQueue { queue_id } => {
            delete_passage_queue(tx, queue_id)?;
            Ok(json!({}))
        }
        Request::Prepare { .. } | Request::Relocate { .. } => Err(rejected("invalid_request")),
    }
}

fn verified_stamp(path: &Path, expected_hash: &str) -> Result<FileStamp, &'static str> {
    let before = FileStamp::read(path)?;
    let digest = echo_core::hash_file(path).map_err(|_| "missing")?;
    if before != FileStamp::read(path)? || digest.to_string() != expected_hash {
        return Err("changed");
    }
    Ok(before)
}

fn rejected(code: &str) -> CatalogError {
    CatalogError::new(CatalogErrorKind::Constraint, code)
}

#[cfg(test)]
mod tests;
