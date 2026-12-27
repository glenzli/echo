use echo_catalog::{
    AppendAnalysisRecord, AssetRegistrationInput, RegisterAsset, open_catalog, register_asset,
};
use echo_domain::{AnalysisKind, AnalysisRecord, ContentHash, ModelIdentity};

use super::*;

fn segment(start: f64, text: &str) -> TranscriptSegment {
    TranscriptSegment {
        text: text.to_owned(),
        start,
        end: start + 4.0,
        words: None,
    }
}

#[test]
fn passage_ranking_selects_real_late_segments_and_ignores_unrelated_words() {
    let query = SearchQuery::new("Atlas renewal pricing");
    let parts = vec![
        segment(0.0, "An atlas is a kind of book."),
        segment(1512.1, "The pricing for Atlas was agreed."),
        segment(2175.5, "Atlas renewal pricing was decided at the end."),
        segment(2750.0, "Is Atlas ready?"),
        segment(9800.0, "Atlas renewal pricing."),
    ];
    let hits = rank_passages(&parts, &query, Some(3600_000));
    assert_eq!(hits[0].0, 2_175_500);
    assert_eq!(hits[1].0, 1_512_100);
    assert_eq!(hits.len(), 2);
    assert!(rank_passages(&parts, &SearchQuery::new("silence"), None).is_empty());
    let split = [segment(40.0, "Atlas renewal"), segment(44.3, "pricing")];
    let hits = rank_passages(&split, &query, None);
    assert_eq!(hits, [(40_000, "Atlas renewal pricing".to_owned())]);
}

#[test]
fn a_calibration_has_recall_but_cannot_borrow_asr_timestamps() {
    let root = std::env::temp_dir().join(format!("echo-passage-fixture-{}", std::process::id()));
    let file = root.join("catalog.sqlite");
    let catalog = open_catalog(&file).unwrap();
    let asset_id = catalog
        .with_transaction(|tx| -> Result<_, CatalogError> {
            let asset_id = match register_asset(
                tx,
                &AssetRegistrationInput {
                    content_hash: ContentHash::new([98; 32]),
                    path: Path::new("/fixture/meeting.wav"),
                    size_bytes: 100,
                    codec: Some("pcm"),
                    duration_millis: Some(3600_000),
                    recorded_at_millis: None,
                    imported_at_millis: 1,
                },
            )? {
                RegisterAsset::Created(asset) | RegisterAsset::Existed(asset) => asset.id,
            };
            echo_catalog::record_analysis(
                tx,
                &AppendAnalysisRecord {
                    asset_id,
                    record: AnalysisRecord {
                        kind: AnalysisKind::Transcript,
                        value: serde_json::to_value(TranscriptPayload {
                            model: "fixture".into(),
                            language: Some("en".into()),
                            text: "Budget renewal".into(),
                            segments: vec![segment(1250.0, "Budget renewal")],
                            runtime: None,
                        })
                        .unwrap(),
                        model: ModelIdentity::new("fixture".into(), "1".into()),
                        confidence: None,
                        recorded_at_millis: 1,
                    },
                },
            )?;
            echo_catalog::index_transcript(tx, &asset_id.to_string(), "Budget renewal")?;
            Ok(asset_id.to_string())
        })
        .unwrap();
    let path = file.to_str().unwrap();
    let matches =
        library_text_matches(path, "renwal", &[], std::slice::from_ref(&asset_id)).unwrap();
    assert_eq!(matches.len(), 1);
    assert_eq!(matches[0].evidence, "transcript");
    let excerpts = library_search_passages(path, &asset_id, "renwal").unwrap();
    assert_eq!(excerpts.len(), 1);
    assert_eq!(excerpts[0].start_millis, 1_250_000);
    assert_eq!(excerpts[0].original_path, "/fixture/meeting.wav");

    catalog.with_transaction(|tx| -> Result<(), CatalogError> {
        tx.execute(
            "INSERT INTO metadata_calibration_revisions (asset_id, transcript_text, created_at_millis) \
                 VALUES (?1, 'Corrected renewal', 2)",
            [&asset_id],
        )?;
        echo_catalog::index_transcript(tx, &asset_id, "Budget renewal")?;
        Ok(())
    }).unwrap();
    let matches = library_text_matches(path, "Corrected", &[], &[asset_id.clone()]).unwrap();
    assert_eq!(matches.len(), 1);
    assert!(
        library_search_passages(path, &asset_id, "renewal")
            .unwrap()
            .is_empty()
    );
    drop(catalog);
    std::fs::remove_dir_all(root).unwrap();
}
