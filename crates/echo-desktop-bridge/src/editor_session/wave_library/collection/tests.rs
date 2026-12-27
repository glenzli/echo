use super::*;
use echo_catalog::{AssetRegistrationInput, RegisterAsset, WaveEditingCopy};
use echo_domain::{AdjustmentEffects, AdjustmentGraph, ContentHash, FadeCurve, FadeCurves};
use std::fs;
use uuid::Uuid;

#[test]
fn returns_use_the_saved_copy_version_after_the_library_source_advances() {
    let root = std::env::temp_dir().join(format!("echo-wave-return-{}", Uuid::now_v7()));
    let catalog = root.join("catalog.sqlite");
    let db = echo_catalog::open_catalog(&catalog).unwrap();
    let copy_id = Uuid::now_v7();
    let source = db
        .with_transaction(|tx| -> Result<_, CatalogError> {
            let RegisterAsset::Created(asset) = echo_catalog::register_asset(
                tx,
                &AssetRegistrationInput {
                    content_hash: ContentHash::new([13; 32]),
                    path: &root.join("original.wav"),
                    size_bytes: 120,
                    codec: Some("pcm"),
                    duration_millis: Some(1000),
                    recorded_at_millis: None,
                    imported_at_millis: 1,
                },
            )?
            else {
                panic!("new asset expected")
            };
            let original = WaveReturnSource::Recording {
                id: asset.id,
                revision: 0,
            };
            echo_catalog::record_wave_editing_copy(
                tx,
                &WaveEditingCopy {
                    id: copy_id,
                    label: "Original.wav".into(),
                    created_at_millis: 2,
                    project_path: "wave-handoffs/project-older/Editing copy.echo".into(),
                    library_sound: None,
                    sources: vec![original],
                },
            )?;
            let adjusted = AdjustmentGraph::new(
                1000,
                0,
                900,
                0,
                0,
                AdjustmentEffects::new(
                    FadeCurves::new(FadeCurve::Linear, FadeCurve::Linear),
                    -450,
                    0,
                ),
            )
            .unwrap();
            assert!(
                echo_catalog::record_adjustment_graph(tx, asset.id, adjusted, 3)?.revision_id > 0
            );
            Ok(original)
        })
        .unwrap();
    drop(db);

    let exported = root.join("return.wav");
    fs::write(&exported, [1, 2, 3]).unwrap();
    let catalog_text = catalog.to_str().unwrap();
    let exported_text = exported.to_str().unwrap();
    assert!(
        queue_wave_collection(
            catalog_text,
            exported_text,
            true,
            "[]",
            &Uuid::now_v7().to_string()
        )
        .is_err()
    );
    let job = queue_wave_collection(
        catalog_text,
        exported_text,
        true,
        "[]",
        &copy_id.to_string(),
    )
    .unwrap();

    let db = echo_catalog::open_catalog(&catalog).unwrap();
    let payload = db
        .with_transaction(|tx| echo_catalog::job_by_id(tx, &job))
        .unwrap()
        .unwrap()
        .payload;
    let request: MaterialImportPayload = serde_json::from_value(payload).unwrap();
    let evidence = request.wave_return.unwrap();
    assert_eq!(evidence.sources, [source]);
    assert_eq!(
        evidence.output_hash,
        echo_core::hash_file(&exported).unwrap()
    );
    drop(db);
    fs::remove_dir_all(root).unwrap();
}
