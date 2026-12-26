//! User-confirmed relationships between an exported Wave result and saved Echo
//! sounds. The library ledger uses versioned Catalog metadata so portable
//! editor projects can retain the Catalog schema understood by Wave.

use std::path::Path;

use echo_domain::{AssetId, ContentHash, SoundAssemblyId};
use rusqlite::{OptionalExtension, Transaction, params};
use serde::{Deserialize, Serialize};

use crate::{
    AssetLookup, CatalogError, CatalogErrorKind, adjustment_graph_at_revision, find_by_id,
    sound_assembly_at_revision,
};

const PREFIX: &str = "echo.wave-relationship/1";

/// An exact version of the library sound the user associates with the export.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum WaveReturnSource {
    Recording { id: AssetId, revision: i64 },
    Assembly { id: SoundAssemblyId, revision: i64 },
}

impl WaveReturnSource {
    fn id(self) -> String {
        match self {
            Self::Recording { id, .. } => id.to_string(),
            Self::Assembly { id, .. } => id.to_string(),
        }
    }

    fn revision_key(self) -> String {
        match self {
            Self::Recording { revision, .. } => format!("recording/{revision}"),
            Self::Assembly { revision, .. } => format!("assembly/{revision}"),
        }
    }

    fn content_identity(self, tx: &Transaction<'_>) -> Result<Option<ContentHash>, CatalogError> {
        match self {
            Self::Recording { id, revision } if revision >= 0 => {
                let AssetLookup::Found(asset) = find_by_id(tx, id)? else {
                    return Err(invalid_source());
                };
                if revision > 0 && adjustment_graph_at_revision(tx, id, revision)?.is_none() {
                    return Err(invalid_source());
                }
                Ok(Some(asset.original.content_hash))
            }
            Self::Assembly { id, revision } if revision > 0 => {
                if sound_assembly_at_revision(tx, id, revision)?.is_none() {
                    return Err(invalid_source());
                }
                Ok(None)
            }
            _ => Err(invalid_source()),
        }
    }
}

/// Queued association intent. The hash names the file selected for intake.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WaveReturnEvidence {
    pub output_hash: ContentHash,
    pub sources: Vec<WaveReturnSource>,
}

impl WaveReturnEvidence {
    /// Checks the exact source versions before queuing a linked collection.
    ///
    /// # Errors
    /// Returns an error when any selected version is unavailable.
    pub fn verify_sources(&self, tx: &Transaction<'_>) -> Result<(), CatalogError> {
        for source in &self.sources {
            source.content_identity(tx)?;
        }
        Ok(())
    }
}

#[derive(Debug, Serialize, Deserialize)]
struct WaveReturnLink {
    result: AssetId,
    output_hash: ContentHash,
    source: WaveReturnSource,
    original_hash: Option<ContentHash>,
    collected_at_millis: i64,
}

/// A library relation as seen from either endpoint, with current navigation info.
#[derive(Debug, Serialize)]
pub struct RelatedWaveSound {
    pub id: String,
    pub label: String,
    pub is_source: bool,
    pub source: WaveReturnSource,
    pub result: AssetId,
    pub in_memory: bool,
    pub in_materials: bool,
}

fn keys(result: AssetId, source: WaveReturnSource) -> (String, String) {
    let id = source.id();
    let revision = source.revision_key();
    (
        format!("{PREFIX}/result/{result}/{id}/{revision}"),
        format!("{PREFIX}/source/{id}/{result}/{revision}"),
    )
}

/// Records both directions of an association at material intake's commit point.
/// Byte-identical returns keep the same identity and do not create self links.
///
/// # Errors
/// Rejects a mismatched result or unavailable saved version.
pub fn record_wave_return(
    tx: &Transaction<'_>,
    result: AssetId,
    evidence: &WaveReturnEvidence,
    now: i64,
) -> Result<(), CatalogError> {
    let AssetLookup::Found(asset) = find_by_id(tx, result)? else {
        return Err(relation_error("collected sound is unavailable"));
    };
    if asset.original.content_hash != evidence.output_hash {
        return Err(relation_error(
            "collected sound differs from the selected Wave export",
        ));
    }
    for &source in &evidence.sources {
        let original_hash = source.content_identity(tx)?;
        if matches!(source, WaveReturnSource::Recording { id, .. } if id == result) {
            continue;
        }
        let (record, index) = keys(result, source);
        let encoded = serde_json::to_string(&WaveReturnLink {
            result,
            output_hash: evidence.output_hash,
            source,
            original_hash,
            collected_at_millis: now,
        })
        .map_err(|error| relation_error(error.to_string()))?;
        let mut insert =
            tx.prepare_cached("INSERT OR IGNORE INTO catalog_meta (key, value) VALUES (?1, ?2)")?;
        insert.execute(params![&record, encoded])?;
        insert.execute(params![index, record])?;
    }
    Ok(())
}

/// Lists a bounded page of declared relationships from either endpoint.
///
/// # Errors
/// Returns a failure for an invalid sound identity or corrupt ledger record.
pub fn related_wave_sounds(
    tx: &Transaction<'_>,
    sound: AssetId,
    offset: u32,
) -> Result<Vec<RelatedWaveSound>, CatalogError> {
    let id = sound.to_string();
    let mut statement = tx.prepare_cached(
        "SELECT record.value, 1, record.key FROM catalog_meta record WHERE record.key GLOB ?1
         UNION ALL
         SELECT record.value, 0, pointer.key FROM catalog_meta pointer
         JOIN catalog_meta record ON record.key = pointer.value WHERE pointer.key GLOB ?2
         ORDER BY 3 LIMIT 32 OFFSET ?3",
    )?;
    let rows = statement.query_map(
        params![
            format!("{PREFIX}/result/{id}/*"),
            format!("{PREFIX}/source/{id}/*"),
            offset
        ],
        |row| Ok((row.get::<_, String>(0)?, row.get::<_, bool>(1)?)),
    )?;
    rows.map(|row| {
        let (json, is_source) = row?;
        let link: WaveReturnLink = serde_json::from_str(&json)
            .map_err(|error| relation_error(error.to_string()))?;
        let other_id = if is_source { link.source.id() } else { link.result.to_string() };
        let assembly_revision = match link.source {
            WaveReturnSource::Assembly { revision, .. } if is_source => Some(revision),
            _ => None,
        };
        let (appearance, in_memory, in_materials) = tx.query_row(
            "SELECT COALESCE(revision.name, asset.path, ''), item.in_memory, item.in_materials
             FROM sound_items item LEFT JOIN assets asset ON asset.id = item.asset_id
             LEFT JOIN sound_assembly_revisions revision ON revision.id = ?2 AND revision.assembly_id = item.assembly_id
             WHERE item.id = ?1",
            params![other_id, assembly_revision],
            |row| Ok((row.get::<_, String>(0)?, row.get(1)?, row.get(2)?)),
        ).optional()?.unwrap_or_default();
        let label = if assembly_revision.is_some() {
            appearance
        } else {
            Path::new(&appearance).file_name().map_or_else(String::new, |name| name.to_string_lossy().into_owned())
        };
        Ok(RelatedWaveSound { id: other_id, label, is_source, source: link.source, result: link.result, in_memory, in_materials })
    }).collect()
}

/// Removes a user-confirmed relationship while retaining both library sounds.
///
/// # Errors
/// Returns a failure when the ledger cannot be written.
pub fn remove_wave_return(
    tx: &Transaction<'_>,
    result: AssetId,
    source: WaveReturnSource,
) -> Result<(), CatalogError> {
    let (record, index) = keys(result, source);
    tx.execute(
        "DELETE FROM catalog_meta WHERE key IN (?1, ?2)",
        params![record, index],
    )?;
    Ok(())
}

fn invalid_source() -> CatalogError {
    relation_error("a selected library source version is unavailable")
}

fn relation_error(message: impl Into<String>) -> CatalogError {
    CatalogError::new(CatalogErrorKind::Other, message)
}
