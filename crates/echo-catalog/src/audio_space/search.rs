//! Lightweight local search and ranking facts. Playback and editing detail are
//! read through the ordinary scoped audio-space projection.

use std::{collections::HashSet, path::PathBuf};

use echo_domain::{AssetId, MetadataFields};
use rusqlite::{Transaction, types::Type};

use super::{
    BROWSE_ANALYSIS_COLUMNS, BROWSE_CALIBRATION_COLUMNS, BROWSE_CALIBRATION_JOIN,
    assembly_path_status, browse_metadata_from_row, browse_source_metadata,
};
use crate::{CatalogError, SourceMetadata};

#[derive(Debug)]
pub struct MemorySearchRecord {
    pub id: String,
    pub path: PathBuf,
    pub path_status: String,
    pub duration_millis: u64,
    pub recorded_at_millis: i64,
    pub imported_at_millis: i64,
    pub in_memory: bool,
    pub is_assembly: bool,
    pub liked: bool,
    pub rating: u8,
    pub last_listened_at_millis: i64,
    pub metadata: MetadataFields,
    pub source_metadata: Option<SourceMetadata>,
}

/// Reads the current memory search corpus in audio-space order. A selected Wave
/// preview may be outside the memory collection, so its identity can be included
/// for the caller to resolve effective paths and duration.
///
/// # Errors
/// Returns a catalog error when the search rows cannot be read.
///
/// # Panics
/// Has the same stored metadata requirements as the full audio-space read.
pub fn list_memory_search_records(
    transaction: &Transaction<'_>,
    preview_ids: &HashSet<String>,
) -> Result<Vec<MemorySearchRecord>, CatalogError> {
    let preview_ids_json = serde_json::to_string(preview_ids).expect("asset identities serialize");
    let mut statement = transaction.prepare(&format!(
        "SELECT a.id, a.path, a.path_status, a.duration_millis, a.recorded_at_millis,
                a.imported_at_millis, COALESCE(s.in_memory, 1),
                COALESCE(u.liked, 0), COALESCE(u.rating, 0), COALESCE(u.last_listened_at_millis, 0),
                m.container_format, m.sample_rate, m.channel_count, m.entries_json,
                {BROWSE_ANALYSIS_COLUMNS}, {BROWSE_CALIBRATION_COLUMNS}
         FROM assets a LEFT JOIN sound_items s ON s.asset_id = a.id
         LEFT JOIN sound_user_state u ON u.asset_id = a.id
         LEFT JOIN asset_source_metadata m ON m.asset_id = a.id
         {BROWSE_CALIBRATION_JOIN}
         WHERE COALESCE(s.in_memory, 1) OR a.id IN (SELECT value FROM json_each(?1))
         ORDER BY a.imported_at_millis DESC, a.id DESC",
    ))?;
    let mut assets = statement
        .query_map([preview_ids_json], search_record_from_row)?
        .collect::<Result<Vec<_>, _>>()?;

    let mixes = crate::assembly_memories(transaction)?;
    if !mixes.is_empty() {
        let memberships = crate::sound_memberships(transaction)?;
        for mix in mixes {
            let Some(membership) = memberships.get(&mix.id) else {
                continue;
            };
            if membership.in_memory || preview_ids.contains(&mix.id) {
                assets.push(MemorySearchRecord {
                    id: mix.id,
                    path_status: assembly_path_status(&mix.path).to_owned(),
                    path: mix.path,
                    duration_millis: mix.duration_millis,
                    recorded_at_millis: 0,
                    imported_at_millis: mix.created_at_millis,
                    in_memory: membership.in_memory,
                    is_assembly: true,
                    liked: mix.liked,
                    rating: mix.rating,
                    last_listened_at_millis: mix.last_listened_at_millis,
                    metadata: MetadataFields {
                        sound_caption: mix.name,
                        ..MetadataFields::default()
                    },
                    source_metadata: None,
                });
            }
        }
        assets.sort_by(|left, right| {
            right
                .imported_at_millis
                .cmp(&left.imported_at_millis)
                .then_with(|| right.id.cmp(&left.id))
        });
    }
    Ok(assets)
}

fn search_record_from_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<MemorySearchRecord> {
    let id: String = row.get(0)?;
    let asset_id = id.parse::<AssetId>().map_err(|error| {
        rusqlite::Error::FromSqlConversionFailure(0, Type::Text, Box::new(error))
    })?;
    Ok(MemorySearchRecord {
        id,
        path: row.get::<_, String>(1)?.into(),
        path_status: row.get(2)?,
        duration_millis: row.get::<_, Option<i64>>(3)?.map_or(0, |duration| {
            u64::try_from(duration).expect("stored duration is non-negative")
        }),
        recorded_at_millis: row.get::<_, Option<i64>>(4)?.unwrap_or_default(),
        imported_at_millis: row.get(5)?,
        in_memory: row.get(6)?,
        is_assembly: false,
        liked: row.get(7)?,
        rating: row.get(8)?,
        last_listened_at_millis: row.get(9)?,
        metadata: browse_metadata_from_row(row, asset_id)?.effective_metadata,
        source_metadata: browse_source_metadata(row)?,
    })
}
