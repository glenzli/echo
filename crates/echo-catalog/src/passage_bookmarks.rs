//! Personal bookmarks on the immutable original timeline and ordered queues.

use std::path::Path;

use rusqlite::{OptionalExtension, Row, Transaction, params};
use serde::Serialize;

use crate::{CatalogError, CatalogErrorKind};

// An additive Library extension. Older Echo readers and Wave archives keep
// their catalog contract. A bookmark intentionally outlives its asset row.
const SCHEMA: &str = "
CREATE TABLE IF NOT EXISTS passage_bookmarks (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    original_id TEXT NOT NULL,
    content_hash TEXT NOT NULL,
    original_name TEXT NOT NULL,
    label TEXT NOT NULL,
    start_millis INTEGER NOT NULL CHECK (start_millis >= 0),
    end_millis INTEGER NOT NULL CHECK (end_millis > start_millis)
);
CREATE TABLE IF NOT EXISTS passage_queues (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    name TEXT NOT NULL
);
CREATE TABLE IF NOT EXISTS passage_queue_members (
    queue_id INTEGER NOT NULL REFERENCES passage_queues(id) ON DELETE CASCADE,
    bookmark_id INTEGER NOT NULL REFERENCES passage_bookmarks(id) ON DELETE CASCADE,
    position INTEGER NOT NULL,
    PRIMARY KEY (queue_id, bookmark_id)
);
CREATE INDEX IF NOT EXISTS passage_queue_order
    ON passage_queue_members(queue_id, position, bookmark_id);
CREATE INDEX IF NOT EXISTS passage_bookmark_memberships
    ON passage_queue_members(bookmark_id);
CREATE TABLE IF NOT EXISTS passage_queue_resume (
    queue_id INTEGER PRIMARY KEY,
    bookmark_id INTEGER NOT NULL,
    source_millis INTEGER NOT NULL CHECK (source_millis >= 0),
    FOREIGN KEY (queue_id, bookmark_id)
        REFERENCES passage_queue_members(queue_id, bookmark_id) ON DELETE CASCADE
);
CREATE INDEX IF NOT EXISTS passage_queue_resume_bookmark ON passage_queue_resume(bookmark_id);";

/// Installs the Library extension in one transaction.
/// # Errors
/// Returns a catalog error when creation fails.
pub fn initialize_passage_bookmarks(tx: &Transaction<'_>) -> Result<(), CatalogError> {
    tx.execute_batch(SCHEMA)?;
    Ok(())
}

/// An original currently registered for an immutable content identity.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PassageOriginal {
    pub id: String,
    pub content_hash: String,
    pub path: String,
    pub duration_millis: Option<i64>,
    pub present: bool,
}

/// A saved passage, possibly without a registered original.
#[derive(Debug)]
pub struct PassageBookmark {
    pub id: i64,
    pub label: String,
    pub original_id: String,
    pub original_name: String,
    pub start_millis: i64,
    pub end_millis: i64,
    pub original: Option<PassageOriginal>,
}

/// A reusable, user-ordered listening queue.
#[derive(Debug, Serialize)]
pub struct PassageQueue {
    pub id: i64,
    pub name: String,
}

/// One queue's saved cursor on a particular bookmark's original timeline.
#[derive(Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PassageQueueResume {
    pub bookmark_id: i64,
    pub source_millis: i64,
}

/// Reads the saved position without interpreting the current physical source.
/// # Errors
/// Returns a catalog error when the cursor cannot be read.
pub fn passage_queue_resume(
    tx: &Transaction<'_>,
    queue_id: i64,
) -> Result<Option<PassageQueueResume>, CatalogError> {
    Ok(tx
        .query_row(
            "SELECT bookmark_id, source_millis FROM passage_queue_resume WHERE queue_id=?1",
            [queue_id],
            |row| {
                Ok(PassageQueueResume {
                    bookmark_id: row.get(0)?,
                    source_millis: row.get(1)?,
                })
            },
        )
        .optional()?)
}

/// Saves a source-time cursor only while the bookmark still belongs to the queue.
/// # Errors
/// Rejects a stale member or a position outside the saved range.
pub fn save_passage_queue_resume(
    tx: &Transaction<'_>,
    queue_id: i64,
    bookmark_id: i64,
    position: i64,
) -> Result<(), CatalogError> {
    if tx.execute(
        "INSERT INTO passage_queue_resume(queue_id, bookmark_id, source_millis)
         SELECT m.queue_id, b.id, ?3 FROM passage_queue_members m
         JOIN passage_bookmarks b ON b.id=m.bookmark_id
         WHERE m.queue_id=?1 AND b.id=?2 AND ?3>=b.start_millis AND ?3<b.end_millis
         ON CONFLICT(queue_id) DO UPDATE
         SET bookmark_id=excluded.bookmark_id, source_millis=excluded.source_millis",
        params![queue_id, bookmark_id, position],
    )? == 0
    {
        return Err(invalid("invalid_queue_resume"));
    }
    Ok(())
}

/// Clears a completed queue's saved position. Repeated calls are harmless.
/// # Errors
/// Returns a catalog error when the write fails.
pub fn clear_passage_queue_resume(tx: &Transaction<'_>, queue_id: i64) -> Result<(), CatalogError> {
    tx.execute(
        "DELETE FROM passage_queue_resume WHERE queue_id=?1",
        [queue_id],
    )?;
    Ok(())
}

/// Resolves a Library original at the time of a user action.
/// # Errors
/// Returns a catalog error when the lookup fails.
pub fn passage_original(
    tx: &Transaction<'_>,
    id: &str,
) -> Result<Option<PassageOriginal>, CatalogError> {
    Ok(tx
        .query_row(
            "SELECT id, content_hash, path, duration_millis, path_status = 'present'
         FROM assets WHERE id = ?1",
            [id],
            |row| read_original(row, 0),
        )
        .optional()?)
}

fn read_original(row: &Row<'_>, offset: usize) -> rusqlite::Result<PassageOriginal> {
    Ok(PassageOriginal {
        id: row.get(offset)?,
        content_hash: row.get(offset + 1)?,
        path: row.get(offset + 2)?,
        duration_millis: row.get(offset + 3)?,
        present: row.get(offset + 4)?,
    })
}

/// Saves a confirmed time range and optionally appends it to a queue.
/// # Errors
/// Rejects empty labels, stale original identity or an invalid original range.
pub fn save_passage_bookmark(
    tx: &Transaction<'_>,
    original_id: &str,
    expected_hash: &str,
    label: &str,
    range: (i64, i64),
    queue_id: Option<i64>,
) -> Result<i64, CatalogError> {
    let (start, end) = range;
    let source = passage_original(tx, original_id)?
        .filter(|source| source.content_hash == expected_hash)
        .ok_or_else(|| invalid("original_removed"))?;
    if start < 0 || end <= start || source.duration_millis.is_none_or(|length| end > length) {
        return Err(invalid("invalid_range"));
    }
    let original_name = Path::new(&source.path)
        .file_name()
        .map_or(source.path.as_str(), |name| {
            name.to_str().unwrap_or(&source.path)
        });
    tx.execute(
        "INSERT INTO passage_bookmarks
         (original_id, content_hash, original_name, label, start_millis, end_millis)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
        params![
            source.id,
            source.content_hash,
            original_name,
            name(label)?,
            start,
            end
        ],
    )?;
    let id = tx.last_insert_rowid();
    if let Some(queue_id) = queue_id {
        append_passage_to_queue(tx, queue_id, id)?;
    }
    Ok(id)
}

const BOOKMARK_COLUMNS: &str = "b.id, b.label, b.original_id, b.original_name,
    b.start_millis, b.end_millis,
    a.id, a.content_hash, a.path, a.duration_millis, a.path_status = 'present'";
const ORIGINAL_JOIN: &str = "LEFT JOIN assets a ON a.content_hash = b.content_hash";

fn read_bookmark(row: &Row<'_>) -> rusqlite::Result<PassageBookmark> {
    let current_id: Option<String> = row.get(6)?;
    Ok(PassageBookmark {
        id: row.get(0)?,
        label: row.get(1)?,
        original_id: row.get(2)?,
        original_name: row.get(3)?,
        start_millis: row.get(4)?,
        end_millis: row.get(5)?,
        original: current_id.map(|_| read_original(row, 6)).transpose()?,
    })
}

/// Lists all bookmarks by creation or one queue in its saved order.
/// # Errors
/// Returns a catalog error when the list cannot be read.
pub fn list_passage_bookmarks(
    tx: &Transaction<'_>,
    queue_id: Option<i64>,
) -> Result<Vec<PassageBookmark>, CatalogError> {
    let bookmarks = format!("SELECT {BOOKMARK_COLUMNS} FROM passage_bookmarks b {ORIGINAL_JOIN}");
    let rows = if let Some(id) = queue_id {
        let mut stmt = tx.prepare(&format!(
            "{bookmarks} JOIN passage_queue_members q ON q.bookmark_id = b.id
             WHERE q.queue_id = ?1 ORDER BY q.position, q.bookmark_id"
        ))?;
        stmt.query_map([id], read_bookmark)?
            .collect::<Result<Vec<_>, _>>()?
    } else {
        let mut stmt = tx.prepare(&format!("{bookmarks} ORDER BY b.id DESC"))?;
        stmt.query_map([], read_bookmark)?
            .collect::<Result<Vec<_>, _>>()?
    };
    Ok(rows)
}

/// Resolves one bookmark by ID, leaving library-wide lists out of audition.
/// # Errors
/// Returns a catalog error when the lookup fails.
pub fn passage_bookmark(
    tx: &Transaction<'_>,
    id: i64,
) -> Result<Option<PassageBookmark>, CatalogError> {
    Ok(tx
        .query_row(
            &format!(
                "SELECT {BOOKMARK_COLUMNS} FROM passage_bookmarks b {ORIGINAL_JOIN} WHERE b.id=?1"
            ),
            [id],
            read_bookmark,
        )
        .optional()?)
}

/// Replaces a path after the caller verifies that the selected file is the same
/// original. Rejects a stale location rather than overriding a concurrent relink.
/// # Errors
/// Returns a catalog error if the expected original no longer matches.
pub fn relocate_passage_original(
    tx: &Transaction<'_>,
    expected: &PassageOriginal,
    path: &str,
) -> Result<(), CatalogError> {
    let changed = tx.execute(
        "UPDATE assets SET path=?1, path_status='present'
         WHERE id=?2 AND content_hash=?3 AND path=?4",
        params![path, expected.id, expected.content_hash, expected.path],
    )?;
    if changed != 1 {
        return Err(invalid("original_moved"));
    }
    Ok(())
}

/// Lists named queues in stable creation order.
/// # Errors
/// Returns a catalog error when the list cannot be read.
pub fn list_passage_queues(tx: &Transaction<'_>) -> Result<Vec<PassageQueue>, CatalogError> {
    let mut stmt = tx.prepare("SELECT id, name FROM passage_queues ORDER BY id")?;
    let queues = stmt
        .query_map([], |row| {
            Ok(PassageQueue {
                id: row.get(0)?,
                name: row.get(1)?,
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(queues)
}

/// Creates a named queue or renames an existing one.
/// # Errors
/// Returns a catalog error if the name is empty or the queue to rename is gone.
pub fn save_passage_queue(
    tx: &Transaction<'_>,
    queue_id: Option<i64>,
    label: &str,
) -> Result<i64, CatalogError> {
    let label = name(label)?;
    if let Some(id) = queue_id {
        if tx.execute(
            "UPDATE passage_queues SET name=?1 WHERE id=?2",
            params![label, id],
        )? != 1
        {
            return Err(invalid("queue_removed"));
        }
        Ok(id)
    } else {
        tx.execute("INSERT INTO passage_queues(name) VALUES (?1)", [label])?;
        Ok(tx.last_insert_rowid())
    }
}

/// Appends a bookmark once. Retrying an existing membership leaves its order intact.
/// # Errors
/// Returns a catalog error when either ID no longer exists.
pub fn append_passage_to_queue(
    tx: &Transaction<'_>,
    queue: i64,
    bookmark: i64,
) -> Result<(), CatalogError> {
    if !tx.query_row(
        "SELECT EXISTS(SELECT 1 FROM passage_queues WHERE id=?1)
         AND EXISTS(SELECT 1 FROM passage_bookmarks WHERE id=?2)",
        params![queue, bookmark],
        |row| row.get::<_, bool>(0),
    )? {
        return Err(invalid("entry_removed"));
    }
    tx.execute(
        "INSERT INTO passage_queue_members(queue_id, bookmark_id, position)
         SELECT ?1, ?2, COALESCE(MAX(position) + 1, 0) FROM passage_queue_members WHERE queue_id=?1
         ON CONFLICT(queue_id, bookmark_id) DO NOTHING",
        params![queue, bookmark],
    )?;
    Ok(())
}

/// Moves a queue member by one place. Endpoints stay in place.
/// # Errors
/// Returns a catalog error when the member no longer exists.
pub fn move_passage_in_queue(
    tx: &Transaction<'_>,
    queue: i64,
    bookmark: i64,
    earlier: bool,
) -> Result<(), CatalogError> {
    let position: i64 = tx
        .query_row(
            "SELECT position FROM passage_queue_members WHERE queue_id=?1 AND bookmark_id=?2",
            params![queue, bookmark],
            |row| row.get(0),
        )
        .optional()?
        .ok_or_else(|| invalid("entry_removed"))?;
    let neighbor: Option<(i64, i64)> = tx
        .query_row(
            if earlier {
                "SELECT bookmark_id, position FROM passage_queue_members
                 WHERE queue_id=?1 AND position < ?2 ORDER BY position DESC LIMIT 1"
            } else {
                "SELECT bookmark_id, position FROM passage_queue_members
                 WHERE queue_id=?1 AND position > ?2 ORDER BY position LIMIT 1"
            },
            params![queue, position],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .optional()?;
    if let Some((other, other_position)) = neighbor {
        tx.execute(
            "UPDATE passage_queue_members
             SET position=CASE WHEN bookmark_id=?2 THEN ?3 ELSE ?4 END
             WHERE queue_id=?1 AND bookmark_id IN (?2, ?5)",
            params![queue, bookmark, other_position, position, other],
        )?;
    }
    Ok(())
}

/// Removes one membership while keeping the saved bookmark.
/// # Errors
/// Returns a catalog error when the write fails.
pub fn remove_passage_from_queue(
    tx: &Transaction<'_>,
    queue: i64,
    bookmark: i64,
) -> Result<(), CatalogError> {
    tx.execute(
        "DELETE FROM passage_queue_resume WHERE queue_id=?1 AND bookmark_id=?2",
        params![queue, bookmark],
    )?;
    tx.execute(
        "DELETE FROM passage_queue_members WHERE queue_id=?1 AND bookmark_id=?2",
        params![queue, bookmark],
    )?;
    Ok(())
}

/// Deletes a bookmark and all memberships. Original and queues are preserved.
/// # Errors
/// Returns a catalog error when the write fails.
pub fn delete_passage_bookmark(tx: &Transaction<'_>, id: i64) -> Result<(), CatalogError> {
    // Keep the extension consistent on connections with foreign keys disabled.
    tx.execute(
        "DELETE FROM passage_queue_resume WHERE bookmark_id=?1",
        [id],
    )?;
    tx.execute(
        "DELETE FROM passage_queue_members WHERE bookmark_id=?1",
        [id],
    )?;
    tx.execute("DELETE FROM passage_bookmarks WHERE id=?1", [id])?;
    Ok(())
}

/// Deletes a queue. Its bookmarks remain available in the library.
/// # Errors
/// Returns a catalog error when the write fails.
pub fn delete_passage_queue(tx: &Transaction<'_>, id: i64) -> Result<(), CatalogError> {
    clear_passage_queue_resume(tx, id)?;
    tx.execute("DELETE FROM passage_queue_members WHERE queue_id=?1", [id])?;
    tx.execute("DELETE FROM passage_queues WHERE id=?1", [id])?;
    Ok(())
}

fn name(value: &str) -> Result<&str, CatalogError> {
    let value = value.trim();
    if value.is_empty() || value.chars().count() > 160 {
        return Err(invalid("invalid_name"));
    }
    Ok(value)
}

fn invalid(code: &str) -> CatalogError {
    CatalogError::new(CatalogErrorKind::Constraint, code)
}

#[cfg(test)]
mod tests;
