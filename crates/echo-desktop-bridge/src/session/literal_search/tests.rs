use std::path::{Path, PathBuf};
use std::time::Instant;

use echo_catalog::{
    AppendAnalysisRecord, AssetRegistrationInput, CatalogError, RegisterAsset, SemanticSource,
    index_semantic_source_text, index_transcript, open_catalog, record_analysis, register_asset,
};
use echo_domain::{AnalysisKind, AnalysisRecord, AssetId, ContentHash, ModelIdentity};
use rusqlite::Transaction;

use crate::session::open_session;

const QUERY: &str = "fixture rain";

#[test]
fn ids_match_detailed_results_across_both_indexes_and_limits() {
    let root = fixture_root("contract");
    let catalog_path = root.join("catalog.sqlite");
    let catalog = open_catalog(&catalog_path).expect("catalog");
    let [evidence_only, overlap, transcript_only] = catalog
        .with_transaction(|tx| -> Result<_, CatalogError> {
            let evidence_only = register_fixture(tx, 0)?;
            let overlap = register_fixture(tx, 1)?;
            let transcript_only = register_fixture(tx, 2)?;
            for id in [evidence_only, overlap] {
                index_semantic_source_text(
                    tx,
                    &SemanticSource {
                        asset_id: id,
                        revision: "fixture".into(),
                        text: QUERY.into(),
                    },
                )?;
            }
            let transcript = transcript_fixture(2);
            for id in [overlap, transcript_only] {
                record_fixture_transcript(tx, id, &transcript)?;
                index_transcript(tx, &id.to_string(), QUERY)?;
            }
            Ok([evidence_only, overlap, transcript_only].map(|id| id.to_string()))
        })
        .expect("seed indexes");
    drop(catalog);

    let session =
        open_session(catalog_path.to_str().unwrap(), root.to_str().unwrap()).expect("session");
    let detailed = session.search(QUERY, 20).expect("detailed results");
    assert_eq!(detailed.len(), 3);
    assert!(
        detailed[..2]
            .iter()
            .any(|hit| hit.asset_id == evidence_only)
    );
    assert!(detailed[..2].iter().any(|hit| hit.asset_id == overlap));
    assert_eq!(detailed[2].asset_id, transcript_only);
    assert_eq!(detailed[2].start_millis, 1_000);
    for limit in [0, 1, 2, 20] {
        let expected = session
            .search(QUERY, limit)
            .expect("detailed results")
            .into_iter()
            .map(|hit| hit.asset_id)
            .collect::<Vec<_>>();
        assert_eq!(session.literal_search_ids(QUERY, limit).unwrap(), expected);
    }
    for query in [" \t", "unmatched fixture"] {
        assert!(session.literal_search_ids(query, 20).unwrap().is_empty());
    }
    drop(session);
    std::fs::remove_dir_all(root).expect("cleanup fixture");
}

#[test]
#[ignore = "synthetic desktop Library benchmark; run explicitly with --ignored --nocapture"]
fn benchmark_library_ids_against_detailed_search() {
    let root = fixture_root("benchmark");
    let catalog_path = root.join("catalog.sqlite");
    let catalog = open_catalog(&catalog_path).expect("catalog");
    catalog
        .with_transaction(|tx| -> Result<(), CatalogError> {
            let transcript = transcript_fixture(256);
            for index in 0..20 {
                let id = register_fixture(tx, index)?;
                for _ in 0..8 {
                    record_fixture_transcript(tx, id, &transcript)?;
                }
                index_transcript(tx, &id.to_string(), QUERY)?;
            }
            Ok(())
        })
        .expect("seed benchmark");
    drop(catalog);
    let session =
        open_session(catalog_path.to_str().unwrap(), root.to_str().unwrap()).expect("session");
    let expected = session
        .search(QUERY, 20)
        .unwrap()
        .into_iter()
        .map(|hit| hit.asset_id)
        .collect::<Vec<_>>();
    assert_eq!(expected.len(), 20);
    assert_eq!(session.literal_search_ids(QUERY, 20).unwrap(), expected);

    let mut detailed_samples = Vec::new();
    let mut ids_samples = Vec::new();
    let mut measure_detailed = || {
        let start = Instant::now();
        let hits = session.search(QUERY, 20).unwrap();
        detailed_samples.push(start.elapsed());
        std::hint::black_box(hits);
    };
    let mut measure_ids = || {
        let start = Instant::now();
        let ids = session.literal_search_ids(QUERY, 20).unwrap();
        ids_samples.push(start.elapsed());
        std::hint::black_box(ids);
    };
    for sample in 0..21 {
        if sample % 2 == 0 {
            measure_detailed();
            measure_ids();
        } else {
            measure_ids();
            measure_detailed();
        }
    }
    detailed_samples.sort_unstable();
    ids_samples.sort_unstable();
    eprintln!(
        "20 synthetic hits, 8 revisions × 256 segments per hit, median of 21: detailed={:?}, ids={:?}",
        detailed_samples[10], ids_samples[10]
    );
    drop(session);
    std::fs::remove_dir_all(root).expect("cleanup fixture");
}

fn fixture_root(label: &str) -> PathBuf {
    std::env::temp_dir().join(format!(
        "echo-literal-search-{}-{label}",
        std::process::id()
    ))
}

fn register_fixture(tx: &Transaction<'_>, index: u8) -> Result<AssetId, CatalogError> {
    let path = format!("/synthetic-search/fixture-{index}.wav");
    let mut hash = [121; 32];
    hash[0] = index;
    let asset = match register_asset(
        tx,
        &AssetRegistrationInput {
            content_hash: ContentHash::new(hash),
            path: Path::new(&path),
            size_bytes: 100,
            codec: Some("pcm"),
            duration_millis: Some(256_000),
            recorded_at_millis: None,
            imported_at_millis: i64::from(index),
        },
    )? {
        RegisterAsset::Created(asset) | RegisterAsset::Existed(asset) => asset,
    };
    Ok(asset.id)
}

fn transcript_fixture(segment_count: u16) -> serde_json::Value {
    let segments = (1..=segment_count)
        .map(|index| serde_json::json!({"text":QUERY,"start":index,"end":index+1}))
        .collect::<Vec<_>>();
    serde_json::json!({"model":"fixture","language":"en","text":QUERY,"segments":segments})
}

fn record_fixture_transcript(
    tx: &Transaction<'_>,
    id: AssetId,
    transcript: &serde_json::Value,
) -> Result<(), CatalogError> {
    record_analysis(
        tx,
        &AppendAnalysisRecord {
            asset_id: id,
            record: AnalysisRecord::new(
                AnalysisKind::Transcript,
                transcript.clone(),
                ModelIdentity::new("fixture".into(), "1".into()),
                None,
                1,
            ),
        },
    )
}
