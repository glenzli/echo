//! Short-lived catalog reads for Library search and original-time excerpts.

use std::{collections::BTreeSet, path::Path};

use echo_catalog::{
    Catalog, CatalogError, SearchEvidence, SearchQuery, open_catalog, search_library_text,
    search_memory_text,
};
use echo_core::{AlignmentPayload, TranscriptPayload, TranscriptSegment};
use rusqlite::{OptionalExtension, Transaction};

use crate::{
    ffi::{LibraryMatchWire, LibraryPassageWire},
    session::aligned_segments,
};

mod aligned_passages;
pub(super) mod assistant;

const MAX_HITS: usize = 160;
const MAX_PASSAGES: usize = 3;

pub(super) fn expand_library_query(
    runtime_endpoint: &str,
    query: &str,
) -> Result<Vec<String>, String> {
    let credential_path = echo_core::infer_runtime_credential_path()
        .map_err(|_| "search_cloud_runtime_unavailable".to_owned())?;
    echo_core::InferRuntimeClient::new(echo_core::InferRuntimeConfig {
        base_url: runtime_endpoint.to_owned(),
        credential_path,
    })
    .expand_library_search(query)
    .map_err(|error| {
        match error.kind {
            echo_core::InferRuntimeErrorKind::Authentication
            | echo_core::InferRuntimeErrorKind::Rejected => "search_cloud_route_unavailable",
            _ => "search_cloud_runtime_unavailable",
        }
        .to_owned()
    })
}

pub(super) fn library_text_matches(
    catalog_path: &str,
    query: &str,
    expansions: &[String],
    eligible_ids: &[String],
) -> Result<Vec<LibraryMatchWire>, String> {
    text_matches(catalog_path, query, expansions, Some(eligible_ids))
}

pub(super) fn library_memory_text_matches(
    catalog_path: &str,
    query: &str,
    expansions: &[String],
) -> Result<Vec<LibraryMatchWire>, String> {
    text_matches(catalog_path, query, expansions, None)
}

fn text_matches(
    catalog_path: &str,
    query: &str,
    expansions: &[String],
    eligible_ids: Option<&[String]>,
) -> Result<Vec<LibraryMatchWire>, String> {
    let catalog = open_catalog(Path::new(catalog_path)).map_err(|error| error.to_string())?;
    catalog
        .with_transaction(|tx| -> Result<_, CatalogError> {
            let mut results = Vec::new();
            let mut seen = BTreeSet::new();
            // The original request always ranks ahead of cloud keyword suggestions.
            for (index, text) in std::iter::once(query)
                .chain(expansions.iter().take(4).map(String::as_str))
                .enumerate()
            {
                let query = SearchQuery::new(text);
                let hits = if eligible_ids.is_some() {
                    search_library_text(tx, &query, eligible_ids, MAX_HITS)?
                } else {
                    search_memory_text(tx, &query, MAX_HITS)?
                };
                for hit in hits {
                    if !seen.insert(hit.asset_id.clone()) {
                        continue;
                    }
                    results.push(LibraryMatchWire {
                        asset_id: hit.asset_id,
                        path: hit.path,
                        evidence: match hit.evidence {
                            SearchEvidence::Transcript => "transcript",
                            SearchEvidence::Description => "description",
                        }
                        .to_owned(),
                        snippet: hit.snippet,
                        quality: if index == 0 { hit.quality as u8 } else { 0 },
                        expanded: index != 0,
                        match_query: if index == 0 {
                            String::new()
                        } else {
                            text.to_owned()
                        },
                    });
                    if results.len() == MAX_HITS {
                        return Ok(results);
                    }
                }
            }
            Ok(results)
        })
        .map_err(|error| error.to_string())
}

pub(super) fn library_search_passages(
    catalog_path: &str,
    asset_id: &str,
    match_query: &str,
) -> Result<Vec<LibraryPassageWire>, String> {
    let query = SearchQuery::new(match_query);
    if query.is_empty() {
        return Ok(Vec::new());
    }
    let catalog = open_catalog(Path::new(catalog_path)).map_err(|error| error.to_string())?;
    Ok(read_search_transcript(&catalog, asset_id)?
        .map_or_else(Vec::new, |transcript| transcript.matching(&query)))
}

#[derive(Debug)]
struct SearchTranscript {
    transcript: TranscriptPayload,
    alignment: Option<AlignmentPayload>,
    original_path: String,
    duration: Option<i64>,
}

fn read_search_transcript(
    catalog: &Catalog,
    asset_id: &str,
) -> Result<Option<SearchTranscript>, String> {
    // Release the SQLite read transaction before JSON parsing and segment ranking.
    let Some((transcript, alignment, path, duration, online)) = catalog
        .with_transaction(|tx| passage_source(tx, asset_id).map_err(CatalogError::from))
        .map_err(|error| error.to_string())?
    else {
        return Ok(None);
    };
    let transcript: TranscriptPayload =
        serde_json::from_str(&transcript).map_err(|_| "invalid_search_transcript".to_owned())?;
    Ok(Some(SearchTranscript {
        transcript,
        alignment: alignment.and_then(|value| serde_json::from_str(&value).ok()),
        original_path: if online { path } else { String::new() },
        duration,
    }))
}

impl SearchTranscript {
    fn matching(&self, query: &SearchQuery) -> Vec<LibraryPassageWire> {
        let mut ranked = self.alignment.as_ref().map_or_else(Vec::new, |alignment| {
            aligned_passages::search(
                &self.transcript.text,
                &alignment.text,
                &alignment.items,
                query,
                self.duration,
            )
        });
        if ranked.is_empty() {
            ranked = if self.alignment.is_some() {
                rank_passages(
                    &aligned_segments(&self.transcript, self.alignment.as_ref()),
                    query,
                    self.duration,
                )
            } else {
                rank_passages(&self.transcript.segments, query, self.duration)
            };
        }
        ranked
            .into_iter()
            .map(|(start, text)| self.passage(start, text))
            .collect()
    }

    fn passage(&self, start_millis: u64, text: String) -> LibraryPassageWire {
        LibraryPassageWire {
            text,
            start_millis,
            original_path: self.original_path.clone(),
        }
    }
}

type PassageSource = (String, Option<String>, String, Option<i64>, bool);

fn passage_source(tx: &Transaction<'_>, asset_id: &str) -> rusqlite::Result<Option<PassageSource>> {
    tx.query_row(
        "SELECT t.value, (SELECT l.value FROM analysis_records l
             WHERE l.asset_id = a.id AND l.kind = 'alignment' AND l.id > t.id
             ORDER BY l.id DESC LIMIT 1),
             a.path, a.duration_millis, a.path_status = 'present'
         FROM analysis_records t JOIN assets a ON a.id = t.asset_id
         WHERE a.id = ?1 AND t.kind = 'transcript'
             AND (SELECT m.transcript_text FROM metadata_calibration_revisions m
                  WHERE m.asset_id = a.id ORDER BY m.id DESC LIMIT 1) IS NULL
         ORDER BY t.id DESC LIMIT 1",
        [asset_id],
        |row| {
            Ok((
                row.get(0)?,
                row.get(1)?,
                row.get(2)?,
                row.get(3)?,
                row.get(4)?,
            ))
        },
    )
    .optional()
}

fn rank_passages(
    segments: &[TranscriptSegment],
    query: &SearchQuery,
    duration: Option<i64>,
) -> Vec<(u64, String)> {
    let mut ranked = Vec::new();
    for (index, segment) in segments.iter().enumerate() {
        let Some(start) = start_millis(segment, duration) else {
            continue;
        };
        let score = query.passage_score(&segment.text);
        if score != 0 {
            ranked.push((score, start, index, false));
        }
        if let Some(next) = segments.get(index + 1)
            && start_millis(next, duration).is_some()
            && next.start >= segment.start
            && next.start - segment.end <= 1.5
        {
            let joined = format!("{} {}", segment.text, next.text);
            let joined_score = query.passage_score(&joined);
            if joined_score > score && joined_score > query.passage_score(&next.text) {
                ranked.push((joined_score, start, index, true));
            }
        }
    }
    ranked.sort_unstable_by_key(|(score, start, index, joined)| {
        (std::cmp::Reverse(*score), *start, *index, *joined)
    });
    let mut seen = BTreeSet::new();
    let mut selected = Vec::new();
    for (_, start, index, joined) in ranked {
        if seen.contains(&index) || joined && seen.contains(&(index + 1)) {
            continue;
        }
        seen.insert(index);
        let text = if joined {
            seen.insert(index + 1);
            format!("{} {}", segments[index].text, segments[index + 1].text)
        } else {
            segments[index].text.clone()
        };
        selected.push((start, excerpt(&text)));
        if selected.len() == MAX_PASSAGES {
            break;
        }
    }
    selected
}

fn start_millis(segment: &TranscriptSegment, duration: Option<i64>) -> Option<u64> {
    if !segment.end.is_finite() || segment.end <= segment.start {
        return None;
    }
    time_millis(segment.start, duration)
}

#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
fn time_millis(seconds: f64, duration: Option<i64>) -> Option<u64> {
    if !seconds.is_finite() || seconds < 0.0 {
        return None;
    }
    let millis = (seconds * 1000.0).round() as u64;
    if millis > i64::MAX as u64
        || duration
            .and_then(|length| u64::try_from(length).ok())
            .is_some_and(|length| millis >= length)
    {
        return None;
    }
    Some(millis)
}

fn excerpt(text: &str) -> String {
    let compact = text.split_whitespace().collect::<Vec<_>>().join(" ");
    let mut chars = compact.chars();
    let mut result = chars.by_ref().take(420).collect::<String>();
    if chars.next().is_some() {
        result.push('…');
    }
    result
}

#[cfg(test)]
mod tests;
