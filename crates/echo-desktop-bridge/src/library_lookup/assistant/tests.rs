use std::cell::Cell;

use echo_catalog::{
    AppendAnalysisRecord, AssetRegistrationInput, RegisterAsset, index_transcript, register_asset,
};
use echo_core::{SearchAssistantMatch, TranscriptPayload, TranscriptSegment};
use echo_domain::{AnalysisKind, AnalysisRecord, ContentHash, ModelIdentity};

use super::*;

fn recording(catalog: &Catalog, byte: u8, words: &str, start: f64) -> String {
    catalog
        .with_transaction(|tx| -> Result<_, echo_catalog::CatalogError> {
            let path = format!("/fixture/meeting-{byte}.wav");
            let RegisterAsset::Created(asset) = register_asset(
                tx,
                &AssetRegistrationInput {
                    content_hash: ContentHash::new([byte; 32]),
                    path: Path::new(&path),
                    size_bytes: 100,
                    codec: None,
                    duration_millis: Some(500_000),
                    recorded_at_millis: None,
                    imported_at_millis: 1,
                },
            )?
            else {
                panic!("new fixture")
            };
            let transcript = TranscriptPayload {
                model: "fixture".into(),
                language: None,
                text: words.into(),
                segments: vec![TranscriptSegment {
                    text: words.into(),
                    start,
                    end: start + 4.0,
                    words: None,
                }],
                runtime: None,
            };
            echo_catalog::record_analysis(
                tx,
                &AppendAnalysisRecord {
                    asset_id: asset.id,
                    record: AnalysisRecord {
                        kind: AnalysisKind::Transcript,
                        value: serde_json::to_value(transcript).unwrap(),
                        model: ModelIdentity::new("fixture".into(), "1".into()),
                        confidence: None,
                        recorded_at_millis: 1,
                    },
                },
            )?;
            let id = asset.id.to_string();
            index_transcript(tx, &id, words)?;
            Ok(id)
        })
        .unwrap()
}

#[test]
fn resumes_with_new_terms_and_only_publishes_a_scoped_real_quote() {
    let catalog = open_catalog(Path::new(":memory:")).unwrap();
    let target = recording(
        &catalog,
        1,
        "We need a security review, then we can launch.",
        42.5,
    );
    let outside = recording(&catalog, 2, "We passed a security review last year.", 18.0);
    let request = LibraryAssistTask::default();
    let passes = Cell::new(0);
    let hits = request
        .search(
            &catalog,
            "等防护核查做完再上线",
            &[target.clone()],
            &[outside],
            |_, _, context| {
                passes.set(passes.get() + 1);
                if passes.get() == 1 {
                    assert!(context.is_empty());
                    return Ok(SearchAssistantDecision {
                        matches: vec![],
                        terms: vec!["security review".into()],
                        names: vec![],
                    });
                }
                assert_eq!(context.len(), 1);
                assert!(context[0].text.contains("then we can launch"));
                Ok(SearchAssistantDecision {
                    matches: vec![
                        SearchAssistantMatch {
                            excerpt: 99,
                            quote: "security review".into(),
                        },
                        SearchAssistantMatch {
                            excerpt: 1,
                            quote: "approval was completed".into(),
                        },
                        SearchAssistantMatch {
                            excerpt: 1,
                            quote: "security review then we can launch".into(),
                        },
                    ],
                    terms: vec![],
                    names: vec![],
                })
            },
        )
        .unwrap();
    assert_eq!(passes.get(), 2);
    assert_eq!(hits.len(), 1);
    assert_eq!(hits[0].asset_id, target);
    assert_eq!(hits[0].text, "security review, then we can launch");
    assert_eq!(hits[0].start_millis, 42_500);
    assert_eq!(hits[0].original_path, "/fixture/meeting-1.wav");
}

#[test]
fn three_round_limit_and_cancellation_stop_further_local_calls() {
    let catalog = open_catalog(Path::new(":memory:")).unwrap();
    let target = recording(&catalog, 3, "Delivery and budget review.", 5.0);
    let passes = Cell::new(0);
    let request = LibraryAssistTask::default();
    let hits = request
        .search(
            &catalog,
            "quantum telescope",
            &[target.clone()],
            &[],
            |_, _, _| {
                passes.set(passes.get() + 1);
                Ok(SearchAssistantDecision {
                    matches: vec![],
                    terms: vec![format!("new {}", passes.get())],
                    names: vec![],
                })
            },
        )
        .unwrap();
    assert!(hits.is_empty());
    assert_eq!(passes.get(), 3);

    let request = LibraryAssistTask::default();
    let hits = request
        .search(&catalog, "quantum telescope", &[target], &[], |_, _, _| {
            assert_eq!(passes.get(), 3);
            passes.set(4);
            request.cancel();
            Ok(SearchAssistantDecision {
                matches: vec![],
                terms: vec!["another".into()],
                names: vec![],
            })
        })
        .unwrap();
    assert_eq!(passes.get(), 4);
    assert!(hits.is_empty());
}

#[test]
fn a_real_quote_with_a_shared_topic_can_still_lack_the_requested_evidence() {
    let catalog = open_catalog(Path::new(":memory:")).unwrap();
    let asset = recording(
        &catalog,
        4,
        "We postponed the rollout until the customer review.",
        12.0,
    );
    let request = LibraryAssistTask::default();
    let hits = request
        .search(
            &catalog,
            "要等安全核查做完才上线的录音",
            &[asset],
            &[],
            |_, _, context| {
                Ok(SearchAssistantDecision {
                    matches: context
                        .first()
                        .map(|item| SearchAssistantMatch {
                            excerpt: item.excerpt,
                            quote: item.text.clone(),
                        })
                        .into_iter()
                        .collect(),
                    terms: vec![],
                    names: vec![],
                })
            },
        )
        .unwrap();
    assert!(hits.is_empty());
}

#[test]
fn matched_transcript_terms_keep_auditable_spelling_recovery() {
    let catalog = open_catalog(Path::new(":memory:")).unwrap();
    let target = recording(&catalog, 5, "Polaris contract renewal is next month.", 26.0);
    let unrelated = recording(&catalog, 6, "The vendor renewal is next month.", 5.0);
    let request = LibraryAssistTask::default();
    let hits = request
        .search(
            &catalog,
            "Polaris renwal",
            &[target.clone(), unrelated],
            &[],
            |_, _, _| {
                Ok(SearchAssistantDecision {
                    matches: vec![],
                    terms: vec!["renewal".into()],
                    names: vec![],
                })
            },
        )
        .unwrap();
    assert_eq!(hits.len(), 1);
    assert_eq!(hits[0].asset_id, target);
    assert_eq!(hits[0].start_millis, 26_000);
}

#[test]
fn malformed_model_output_never_replaces_independent_source_checks() {
    let catalog = open_catalog(Path::new(":memory:")).unwrap();
    let target = recording(&catalog, 7, "We decided to delay the rollout.", 30.0);
    let unrelated = recording(&catalog, 8, "The vendor delivery is delayed.", 3.0);
    let request = LibraryAssistTask::default();
    let passes = Cell::new(0);
    let hits = request
        .search(
            &catalog,
            "把面世时间往后挪",
            &[target.clone(), unrelated],
            &[],
            |_, _, _| {
                passes.set(passes.get() + 1);
                Err("invalid_local_search_review_json".to_owned())
            },
        )
        .unwrap();
    assert_eq!(passes.get(), 3);
    assert_eq!(hits.len(), 1);
    assert_eq!(hits[0].asset_id, target);
}
