//! Local Library text search command.

use std::path::Path;

use anyhow::Context;
use echo_catalog::{SearchQuery, open_catalog, search_library_text};

pub(crate) fn run_search(catalog_path: &Path, query: &str, limit: u64) -> anyhow::Result<()> {
    let catalog = open_catalog(catalog_path)
        .with_context(|| format!("cannot open catalog at {}", catalog_path.display()))?;
    let query = SearchQuery::new(query);
    let limit = usize::try_from(limit).unwrap_or(usize::MAX);
    let hits = catalog
        .with_transaction(|transaction| search_library_text(transaction, &query, None, limit))
        .context("search failed")?;
    if hits.is_empty() {
        println!("no matches");
        return Ok(());
    }
    for hit in hits {
        println!("{}  {}", hit.asset_id, hit.snippet);
    }
    Ok(())
}
