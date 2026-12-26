use super::*;

#[test]
fn event_job_requires_a_valid_asset_identity() {
    let missing = asset_id_of(&serde_json::json!({})).expect_err("missing identity is rejected");
    assert!(missing.to_string().contains("event job lacks asset_id"));

    let malformed = asset_id_of(&serde_json::json!({ "asset_id": "not-an-asset" }))
        .expect_err("malformed identity is rejected");
    assert!(malformed.to_string().contains("bad asset id"));
}

#[test]
fn failed_runtime_attempts_never_publish_sound_event_evidence() {
    use crate::infer_runtime::tests::{FakeTransport, audio_fixture};
    use crate::{InferRuntimeConfig, InferRuntimeError, InferRuntimeErrorKind};
    use echo_catalog::{
        AssetRegistrationInput, JobKind, RegisterAsset, inference_run, open_catalog,
        query_analysis, register_asset,
    };
    use echo_domain::{AnalysisKind, ContentHash};

    let root = std::env::temp_dir().join(format!(
        "echo-worker-audio-events-{}",
        echo_domain::AssetId::new()
    ));
    let source = audio_fixture();
    let catalog = open_catalog(&root.join("catalog.sqlite")).expect("catalog opens");
    let asset_id = catalog
        .with_transaction(|tx| {
            let registered = register_asset(
                tx,
                &AssetRegistrationInput {
                    content_hash: ContentHash::new([23; 32]),
                    path: &source,
                    size_bytes: std::fs::metadata(&source).unwrap().len(),
                    codec: Some("pcm"),
                    duration_millis: Some(2_000),
                    recorded_at_millis: None,
                    imported_at_millis: 1,
                },
            )?;
            let RegisterAsset::Created(asset) = registered else {
                panic!("fresh fixture")
            };
            Ok::<_, echo_catalog::CatalogError>(asset.id)
        })
        .unwrap();
    let config = WorkerConfig {
        cache_root: root.join("cache"),
        infer_runtime: InferRuntimeConfig {
            base_url: String::new(),
            credential_path: root.join("missing-infer-runtime.token"),
        },
    };

    for (code, failure, expected) in [
        (
            "runtime_credential_unavailable",
            InferRuntimeErrorKind::Authentication,
            CoreErrorKind::InferenceRejected,
        ),
        (
            "runtime_unavailable",
            InferRuntimeErrorKind::Unavailable,
            CoreErrorKind::InferenceUnavailable,
        ),
    ] {
        let job = ClaimedJob {
            id: code.to_owned(),
            kind: JobKind::DetectAudioEvents,
            payload: serde_json::json!({ "asset_id": asset_id.to_string() }),
        };
        catalog
            .with_transaction(|tx| {
                echo_catalog::enqueue_job(tx, &job.id, job.kind, &job.payload, 2)
            })
            .unwrap();
        let client = InferRuntimeClient::with_transport(FakeTransport::audio_event_failure(
            InferRuntimeError::new(failure, code, None),
        ));
        let error = dispatch_with_client(&catalog, &config, &job, &client)
            .expect_err("analysis is unavailable");
        assert_eq!(error.kind, expected);
        let run = catalog
            .with_transaction(|tx| inference_run(tx, &job.id))
            .unwrap()
            .unwrap();
        assert_eq!(run.state, echo_catalog::InferenceRunState::Failed);
        assert_eq!(run.intent, crate::AUDIO_EVENT_DETECTION_INTENT);
        assert_eq!(run.error_code.as_deref(), Some(code));
        assert!(run.snapshot.is_none());
    }
    let records = catalog
        .with_transaction(|tx| {
            query_analysis(tx, asset_id).map_err(|error| {
                echo_catalog::CatalogError::new(
                    echo_catalog::CatalogErrorKind::Other,
                    error.to_string(),
                )
            })
        })
        .unwrap();
    assert!(!records.iter().any(|record| matches!(
        record.kind,
        AnalysisKind::AudioEvents | AnalysisKind::Contextual
    )));
    drop(catalog);
    std::fs::remove_file(source).unwrap();
    std::fs::remove_dir_all(root).unwrap();
}
