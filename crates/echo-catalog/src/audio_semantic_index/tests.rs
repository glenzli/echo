use super::*;
use crate::{AssetRegistrationInput, RegisterAsset, open_catalog, register_asset};
use echo_domain::ContentHash;
use std::path::Path;

#[test]
fn only_present_current_sources_in_the_exact_space_are_searchable() {
    let root = std::env::temp_dir().join(format!("echo-clap-index-{}", std::process::id()));
    let catalog = open_catalog(&root.join("catalog.sqlite")).expect("catalog");
    catalog
        .with_transaction(|transaction| -> Result<_, CatalogError> {
            let mut query = vec![0.0; CLAP_DIMENSIONS];
            query[0] = 1.0;
            let mut ids = Vec::new();
            for index in 0..4_u8 {
                let hash = ContentHash::new([index + 17; 32]);
                let asset = match register_asset(
                    transaction,
                    &AssetRegistrationInput {
                        content_hash: hash.clone(),
                        path: Path::new(&format!("/clap/{index}.wav")),
                        size_bytes: 100,
                        codec: Some("pcm"),
                        duration_millis: Some(8000),
                        recorded_at_millis: None,
                        imported_at_millis: i64::from(index),
                    },
                )? {
                    RegisterAsset::Created(asset) | RegisterAsset::Existed(asset) => asset,
                };
                let source = AudioSemanticSource {
                    asset_id: asset.id,
                    source_revision: format!("echo:clap-audio:v1:{hash}"),
                    path: format!("/clap/{index}.wav"),
                    duration_millis: 8000,
                };
                upsert_audio_semantic_segment(
                    transaction,
                    &source,
                    if index == 3 {
                        "other-space"
                    } else {
                        "fixture-space"
                    },
                    &query,
                    &serde_json::json!({}),
                    1,
                )?;
                ids.push(asset.id.to_string());
            }
            transaction.execute(
                "UPDATE assets SET path_status='missing' WHERE id=?1",
                [&ids[1]],
            )?;
            transaction.execute(
                "UPDATE audio_semantic_segments SET source_revision='obsolete' WHERE asset_id=?1",
                [&ids[2]],
            )?;
            let hits = search_audio_semantic_segments(transaction, &query, "fixture-space", 20)?;
            assert_eq!(hits.len(), 1);
            assert_eq!(hits[0].asset_id, ids[0]);
            assert!((hits[0].score - 1.0).abs() < 1e-6);
            assert!(
                search_audio_semantic_segments(transaction, &query[..511], "fixture-space", 20)
                    .is_err()
            );
            for component in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
                let mut corrupt = vec![0; CLAP_DIMENSIONS * 4];
                corrupt[..4].copy_from_slice(&component.to_le_bytes());
                transaction.execute(
                    "UPDATE audio_semantic_segments SET vector=?2 WHERE asset_id=?1",
                    rusqlite::params![&ids[0], corrupt],
                )?;
                let error = search_audio_semantic_segments(transaction, &query, "fixture-space", 0)
                    .expect_err("stored corruption remains an error at limit zero");
                assert_eq!(
                    error.message,
                    "stored CLAP vector contains a non-finite value"
                );
            }
            query[0] = f32::NAN;
            let error = search_audio_semantic_segments(transaction, &query, "fixture-space", 20)
                .expect_err("invalid query is rejected before inspecting stored vectors");
            assert_eq!(error.message, "invalid CLAP audio query");
            Ok(())
        })
        .expect("index lifecycle");
    drop(catalog);
    let _ = std::fs::remove_dir_all(root);
}

#[test]
fn targeted_eligibility_matches_batch_and_tracks_latest_source_state() {
    let root = std::env::temp_dir().join(format!("echo-clap-target-{}", std::process::id()));
    let catalog = open_catalog(&root.join("catalog.sqlite")).expect("catalog");
    catalog
        .with_transaction(|transaction| -> Result<_, CatalogError> {
            let ids = register_sources(transaction, 8)?;
            transaction.execute(
                "UPDATE assets SET path_status='missing' WHERE id=?1",
                [ids[1].to_string()],
            )?;
            transaction.execute(
                "UPDATE assets SET duration_millis=10001 WHERE id=?1",
                [ids[2].to_string()],
            )?;
            transaction.execute(
                "DELETE FROM analysis_records WHERE asset_id=?1",
                [ids[3].to_string()],
            )?;
            append_transcript(transaction, ids[4], "speech")?;
            append_transcript(transaction, ids[5], "speech")?;
            append_transcript(transaction, ids[5], "")?;
            let mut vector = vec![0.0; CLAP_DIMENSIONS];
            vector[0] = 1.0;
            for index in [6, 7] {
                let mut source = audio_source_needing_embedding(transaction, ids[index])?
                    .expect("eligible source");
                if index == 7 {
                    source.source_revision = "obsolete".into();
                }
                upsert_audio_semantic_segment(
                    transaction,
                    &source,
                    "fixture",
                    &vector,
                    &serde_json::json!({}),
                    10,
                )?;
            }
            let batch = list_audio_sources_needing_embedding(transaction)?;
            assert_eq!(
                batch
                    .iter()
                    .map(|source| source.asset_id)
                    .collect::<Vec<_>>(),
                vec![ids[0], ids[5], ids[7]]
            );
            for id in ids {
                assert_eq!(
                    audio_source_needing_embedding(transaction, id)?.as_ref(),
                    batch.iter().find(|source| source.asset_id == id)
                );
            }
            assert!(
                audio_source_needing_embedding(transaction, echo_domain::AssetId::new())?.is_none()
            );
            Ok(())
        })
        .expect("targeted source lifecycle");
    drop(catalog);
    std::fs::remove_dir_all(root).expect("cleanup");
}

#[test]
fn limited_audio_results_preserve_scores_and_order_tied_segments() {
    let root = std::env::temp_dir().join(format!("echo-clap-top-{}", std::process::id()));
    let catalog = open_catalog(&root.join("catalog.sqlite")).expect("catalog");
    catalog.with_transaction(|transaction| -> Result<_, CatalogError> {
        let ids = register_sources(transaction, 6)?;
        let mut query = vec![0.0; CLAP_DIMENSIONS];
        query[0] = 1.0;
        for (index, score) in [1.0, 0.8, -1.0, 0.8, 0.0, 0.2].into_iter().enumerate() {
            let source = audio_source_needing_embedding(transaction, ids[index])?.expect("source");
            let mut values = query.clone();
            values[0] = score;
            upsert_audio_semantic_segment(transaction, &source, "ranking", &values, &serde_json::json!({}), 1)?;
        }
        transaction.execute(
            "INSERT INTO audio_semantic_segments (asset_id, start_millis, end_millis, source_revision, embedding_space, vector, runtime_json, updated_at_millis) \
             SELECT asset_id, 1000, end_millis, source_revision, embedding_space, vector, runtime_json, updated_at_millis \
             FROM audio_semantic_segments WHERE asset_id=?1", [ids[0].to_string()])?;
        let all = search_audio_semantic_segments(transaction, &query, "ranking", u64::MAX)?;
        assert_eq!(all.len(), 7);
        assert_eq!((all[0].asset_id.as_str(), all[0].start_millis, all[0].score), (ids[0].to_string().as_str(), 0, 1.0));
        assert_eq!(all[1].start_millis, 1000);
        assert_eq!(all.last().expect("hits").score, -1.0);
        for limit in [0, 1, 2, 4, 7, 8] {
            assert_eq!(search_audio_semantic_segments(transaction, &query, "ranking", limit)?, all[..all.len().min(usize::try_from(limit).expect("bounded"))]);
        }
        Ok(())
    }).expect("ranking parity");
    drop(catalog);
    std::fs::remove_dir_all(root).expect("cleanup");
}

#[test]
fn audio_scores_preserve_signed_zero_order() {
    let root = std::env::temp_dir().join(format!("echo-clap-signed-zero-{}", std::process::id()));
    let catalog = open_catalog(&root.join("catalog.sqlite")).expect("catalog");
    catalog
        .with_transaction(|transaction| -> Result<_, CatalogError> {
            let ids = register_sources(transaction, 2)?;
            for (id, component) in ids.iter().zip([-0.0, 0.0]) {
                let source = audio_source_needing_embedding(transaction, *id)?.expect("source");
                upsert_audio_semantic_segment(
                    transaction,
                    &source,
                    "signed-zero",
                    &[component; CLAP_DIMENSIONS],
                    &serde_json::json!({}),
                    1,
                )?;
            }
            let query = [1.0; CLAP_DIMENSIONS];
            let all = search_audio_semantic_segments(transaction, &query, "signed-zero", 2)?;
            assert_eq!(all[0].asset_id, ids[1].to_string());
            assert_eq!(all[0].score.to_bits(), 0.0_f64.to_bits());
            assert_eq!(all[1].score.to_bits(), (-0.0_f64).to_bits());
            assert_eq!(
                search_audio_semantic_segments(transaction, &query, "signed-zero", 1)?,
                all[..1]
            );
            Ok(())
        })
        .expect("signed-zero parity");
    drop(catalog);
    std::fs::remove_dir_all(root).expect("cleanup");
}

#[test]
#[ignore = "synthetic per-job lookup benchmark; run explicitly with --ignored --nocapture"]
fn benchmark_targeted_job_lookup_against_batch_scan() {
    let root = std::env::temp_dir().join(format!("echo-clap-target-bench-{}", std::process::id()));
    let catalog = open_catalog(&root.join("catalog.sqlite")).expect("catalog");
    catalog.with_transaction(|transaction| -> Result<_, CatalogError> {
        let ids = register_sources(transaction, 2000)?;
        let start = std::time::Instant::now();
        let mut old = Vec::new();
        for id in ids.iter().step_by(20) {
            old.push(list_audio_sources_needing_embedding(transaction)?.into_iter().find(|source| source.asset_id == *id));
        }
        let old_elapsed = start.elapsed();
        let start = std::time::Instant::now();
        let mut current = Vec::new();
        for id in ids.iter().step_by(20) {
            current.push(audio_source_needing_embedding(transaction, *id)?);
        }
        assert_eq!(old, current);
        eprintln!("2000 synthetic sources, 100 queued lookups: batch-scan={old_elapsed:?}, targeted={:?}", start.elapsed());
        Ok(())
    }).expect("lookup benchmark");
    drop(catalog);
    std::fs::remove_dir_all(root).expect("cleanup");
}

fn register_sources(
    transaction: &rusqlite::Transaction<'_>,
    count: u32,
) -> Result<Vec<echo_domain::AssetId>, CatalogError> {
    let mut ids = Vec::new();
    for index in 0..count {
        let mut bytes = [190; 32];
        bytes[..4].copy_from_slice(&index.to_le_bytes());
        let asset = match register_asset(
            transaction,
            &AssetRegistrationInput {
                content_hash: ContentHash::new(bytes),
                path: Path::new(&format!("/synthetic-clap/{index}.wav")),
                size_bytes: 100,
                codec: Some("pcm"),
                duration_millis: Some(8000),
                recorded_at_millis: None,
                imported_at_millis: i64::from(index),
            },
        )? {
            RegisterAsset::Created(asset) | RegisterAsset::Existed(asset) => asset,
        };
        append_transcript(transaction, asset.id, "")?;
        ids.push(asset.id);
    }
    Ok(ids)
}

fn append_transcript(
    transaction: &rusqlite::Transaction<'_>,
    asset_id: echo_domain::AssetId,
    text: &str,
) -> Result<(), CatalogError> {
    crate::record_analysis(
        transaction,
        &crate::AppendAnalysisRecord {
            asset_id,
            record: echo_domain::AnalysisRecord::new(
                echo_domain::AnalysisKind::Transcript,
                serde_json::json!({"text": text}),
                echo_domain::ModelIdentity::new("fixture".into(), "1".into()),
                None,
                1,
            ),
        },
    )
    .map(|_| ())
}
