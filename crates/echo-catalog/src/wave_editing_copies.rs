//! Echo Library's outbound Wave copy history. Portable projects keep their
//! existing Catalog schema and do not contain the library's history.

use std::path::{Component, PathBuf};

use rusqlite::{OptionalExtension, Transaction};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::{CatalogError, CatalogErrorKind, WaveReturnSource};

const PREFIX: &str = "echo.wave-editing-copy/1/";

/// A successfully prepared project and the exact library selection sent into it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WaveEditingCopy {
    pub id: Uuid,
    pub label: String,
    pub created_at_millis: i64,
    pub project_path: PathBuf,
    pub sources: Vec<WaveReturnSource>,
}

fn validate(copy: &WaveEditingCopy) -> Result<(), CatalogError> {
    let mut components = copy.project_path.components();
    let root = components.next();
    let owner = components.next();
    let file = components.next();
    if root != Some(Component::Normal("wave-handoffs".as_ref()))
        || !matches!(owner, Some(Component::Normal(_)))
        || file != Some(Component::Normal("Editing copy.echo".as_ref()))
        || components.next().is_some()
        || copy.created_at_millis < 0
        || copy.sources.is_empty()
        || copy.sources.len() > 256
    {
        return Err(invalid("invalid Wave editing copy record"));
    }
    Ok(())
}

/// Records a prepared editing copy in the originating library.
///
/// # Errors
/// Rejects invalid records and conflicting reuse of an editing copy identity.
pub fn record_wave_editing_copy(
    tx: &Transaction<'_>,
    copy: &WaveEditingCopy,
) -> Result<(), CatalogError> {
    validate(copy)?;
    let value = serde_json::to_string(copy).map_err(|error| invalid(error.to_string()))?;
    tx.execute(
        "INSERT INTO catalog_meta(key, value) VALUES (?1, ?2)",
        (format!("{PREFIX}{}", copy.id), value),
    )?;
    Ok(())
}

/// Reads the editing copy explicitly chosen for a return.
///
/// # Errors
/// Reports an unreadable or invalid record.
pub fn wave_editing_copy(
    tx: &Transaction<'_>,
    id: Uuid,
) -> Result<Option<WaveEditingCopy>, CatalogError> {
    let record = tx
        .query_row(
            "SELECT value FROM catalog_meta WHERE key = ?1",
            [format!("{PREFIX}{id}")],
            |row| row.get::<_, String>(0),
        )
        .optional()?;
    let Some(record) = record else {
        return Ok(None);
    };
    let copy = decode(&record)?;
    if copy.id != id {
        return Err(invalid("editing copy identity does not match its key"));
    }
    Ok(Some(copy))
}

/// Lists recent editing copies from newest to oldest by their time-ordered IDs.
///
/// # Errors
/// Reports unreadable or invalid records.
pub fn recent_wave_editing_copies(
    tx: &Transaction<'_>,
    offset: u32,
) -> Result<Vec<WaveEditingCopy>, CatalogError> {
    let mut statement = tx.prepare_cached(
        "SELECT value FROM catalog_meta WHERE key GLOB ?1 ORDER BY key DESC LIMIT 32 OFFSET ?2",
    )?;
    statement
        .query_map((format!("{PREFIX}*"), offset), |row| {
            row.get::<_, String>(0)
        })?
        .map(|row| decode(&row?))
        .collect()
}

fn decode(json: &str) -> Result<WaveEditingCopy, CatalogError> {
    let copy = serde_json::from_str(json).map_err(|error| invalid(error.to_string()))?;
    validate(&copy)?;
    Ok(copy)
}

fn invalid(message: impl Into<String>) -> CatalogError {
    CatalogError::new(CatalogErrorKind::Constraint, message)
}

#[cfg(test)]
mod tests;
