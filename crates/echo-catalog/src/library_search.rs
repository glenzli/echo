//! Library recall over the existing, rebuildable transcript and description indexes.
//! The query owns normalization for both document and passage matches.

mod query;

use std::collections::BTreeMap;

use rusqlite::{Transaction, params};

use crate::CatalogError;

pub use query::{MatchQuality, SearchQuery};

/// Evidence that matched a Library query.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SearchEvidence {
    Transcript,
    Description,
}

/// An ordered text search result. The snippet is display text, without timestamps.
#[derive(Debug, Clone)]
pub struct LibrarySearchHit {
    pub asset_id: String,
    pub path: String,
    pub snippet: String,
    pub evidence: SearchEvidence,
    pub quality: MatchQuality,
}

/// Searches current indexed evidence without requiring a model or a new catalog revision.
/// Supply the active collection/facet identities to apply the limit inside that scope.
///
/// # Errors
///
/// Returns a catalog error when the search indexes cannot be read.
pub fn search_library_text(
    transaction: &Transaction<'_>,
    query: &SearchQuery,
    scope: Option<&[String]>,
    limit: usize,
) -> Result<Vec<LibrarySearchHit>, CatalogError> {
    if scope.is_some_and(<[String]>::is_empty) {
        return Ok(Vec::new());
    }
    let scope_json = scope
        .map(serde_json::to_string)
        .transpose()
        .map_err(|error| {
            CatalogError::new(crate::error::CatalogErrorKind::Other, error.to_string())
        })?;
    search_index(
        transaction,
        query,
        scope_json
            .as_deref()
            .map_or(SearchScope::Catalog, SearchScope::Ids),
        limit,
    )
}

/// Searches the memory library without materializing its recording identities.
///
/// # Errors
///
/// Returns a catalog error when the search indexes cannot be read.
pub fn search_memory_text(
    transaction: &Transaction<'_>,
    query: &SearchQuery,
    limit: usize,
) -> Result<Vec<LibrarySearchHit>, CatalogError> {
    search_index(transaction, query, SearchScope::Memory, limit)
}

#[derive(Clone, Copy)]
enum SearchScope<'a> {
    Catalog,
    Memory,
    Ids(&'a str),
}

fn search_index(
    transaction: &Transaction<'_>,
    query: &SearchQuery,
    scope: SearchScope<'_>,
    limit: usize,
) -> Result<Vec<LibrarySearchHit>, CatalogError> {
    if limit == 0 {
        return Ok(Vec::new());
    }
    let mut hits = Vec::new();
    let mut seen = std::collections::BTreeSet::new();
    for (quality, expression) in query.expressions() {
        collect_matches(
            transaction,
            &expression,
            scope,
            quality,
            limit,
            &mut hits,
            &mut seen,
        )?;
        if hits.len() == limit {
            return Ok(hits);
        }
    }
    if hits.len() < limit.min(16)
        && let Some(expression) = typo_expression(transaction, query)?
    {
        collect_matches(
            transaction,
            &expression,
            scope,
            MatchQuality::Related,
            limit,
            &mut hits,
            &mut seen,
        )?;
    }
    Ok(hits)
}

fn collect_matches(
    transaction: &Transaction<'_>,
    expression: &str,
    scope: SearchScope<'_>,
    quality: MatchQuality,
    limit: usize,
    hits: &mut Vec<LibrarySearchHit>,
    seen: &mut std::collections::BTreeSet<String>,
) -> Result<(), CatalogError> {
    for (table, evidence) in [
        ("transcript_fts", SearchEvidence::Transcript),
        ("semantic_document_fts", SearchEvidence::Description),
    ] {
        // Only the fixed index name is interpolated. In particular, text typed into the
        // search bar is passed solely as a quoted FTS expression parameter.
        let (scope_filter, ids) = match scope {
            SearchScope::Catalog => ("", None),
            SearchScope::Memory => (
                "AND COALESCE((SELECT s.in_memory FROM sound_items s WHERE s.asset_id = a.id), 1)",
                None,
            ),
            SearchScope::Ids(ids) => (
                "AND doc.asset_id IN (SELECT value FROM json_each(?2))",
                Some(ids),
            ),
        };
        let mut statement = transaction.prepare_cached(&format!(
            "SELECT doc.asset_id, a.path, snippet({table}, 1, '', '', '…', 24)
             FROM {table} doc JOIN assets a ON a.id = doc.asset_id
             WHERE {table} MATCH ?1 {scope_filter}
             ORDER BY rank, doc.asset_id LIMIT ?3"
        ))?;
        let rows = statement.query_map(
            params![expression, ids, i64::try_from(limit).unwrap_or(i64::MAX)],
            |row| {
                let snippet: String = row.get(2)?;
                Ok(LibrarySearchHit {
                    asset_id: row.get(0)?,
                    path: row.get(1)?,
                    snippet: query::display_snippet(&snippet),
                    evidence,
                    quality,
                })
            },
        )?;
        for row in rows {
            let hit = row?;
            if seen.insert(hit.asset_id.clone()) {
                hits.push(hit);
                if hits.len() == limit {
                    return Ok(());
                }
            }
        }
    }
    Ok(())
}

fn typo_expression(
    transaction: &Transaction<'_>,
    query: &SearchQuery,
) -> Result<Option<String>, CatalogError> {
    let words = query.typo_words().collect::<Vec<_>>();
    if words.is_empty() {
        return Ok(None);
    }
    // FTS vocabulary reads existing terms using an indexed prefix range. This
    // temporary virtual table has no data and is never added to the catalog.
    transaction.execute_batch(
        "CREATE VIRTUAL TABLE IF NOT EXISTS temp.library_transcript_vocab \
             USING fts5vocab(main, transcript_fts, row);
         CREATE VIRTUAL TABLE IF NOT EXISTS temp.library_description_vocab \
             USING fts5vocab(main, semantic_document_fts, row);",
    )?;
    let mut fixes = BTreeMap::new();
    for word in words {
        let mut candidates = BTreeMap::<String, i64>::new();
        for table in ["library_transcript_vocab", "library_description_vocab"] {
            let mut statement = transaction.prepare_cached(&format!(
                "SELECT term, doc FROM temp.{table} WHERE term >= ?1 AND term < ?2 LIMIT 256"
            ))?;
            // A first letter anchors the correction. Leave short words and
            // words already attested in the catalog alone.
            let first = &word[..1];
            let upper = format!("{first}\u{10ffff}");
            let rows = statement.query_map(params![first, upper], |row| {
                Ok((row.get::<_, String>(0)?, row.get::<_, i64>(1)?))
            })?;
            for row in rows {
                let (term, count) = row?;
                if query::one_edit_away(word, &term) {
                    *candidates.entry(term).or_default() += count;
                }
            }
            let exact = transaction.query_row(
                &format!("SELECT EXISTS(SELECT 1 FROM temp.{table} WHERE term = ?1)"),
                [word],
                |row| row.get::<_, bool>(0),
            )?;
            if exact {
                candidates.clear();
                break;
            }
        }
        let mut candidates = candidates.into_iter().collect::<Vec<_>>();
        candidates.sort_by(|left, right| right.1.cmp(&left.1).then_with(|| left.0.cmp(&right.0)));
        if !candidates.is_empty() {
            fixes.insert(
                word,
                candidates
                    .into_iter()
                    .take(3)
                    .map(|(term, _)| term)
                    .collect(),
            );
        }
    }
    Ok(query.corrected_expression(&fixes))
}

#[cfg(test)]
mod tests;
