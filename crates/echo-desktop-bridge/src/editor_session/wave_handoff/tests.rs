use super::*;
use echo_catalog::{self, AssetRegistrationInput, RegisterAsset};
use echo_domain::{
    AdjustmentEffects, AdjustmentGraph, AssemblyClip, AssemblyClipId, AssemblyMaster,
    AssemblyTrack, AssemblyTrackId, FadeCurve, FadeCurves, SourceDisclosureKind,
    SourceDisclosureSpan,
};

fn fixture() -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("echo-wave-test-{}", uuid::Uuid::new_v4()));
    fs::create_dir(&dir).unwrap();
    dir.canonicalize().unwrap()
}
fn sound(path: &Path) {
    let count = 4800u32 * 2;
    let mut wave = b"RIFF".to_vec();
    wave.extend((36 + count).to_le_bytes());
    wave.extend(b"WAVEfmt ");
    wave.extend(16u32.to_le_bytes());
    wave.extend(1u16.to_le_bytes());
    wave.extend(1u16.to_le_bytes());
    wave.extend(48000u32.to_le_bytes());
    wave.extend(96000u32.to_le_bytes());
    wave.extend(2u16.to_le_bytes());
    wave.extend(16u16.to_le_bytes());
    wave.extend(b"data");
    wave.extend(count.to_le_bytes());
    wave.resize(44 + count as usize, 0);
    fs::write(path, wave).unwrap();
}
#[test]
fn selected_library_sources_become_private_revision_pinned_projects() {
    let dir = fixture();
    let file = dir.join("sound.wav");
    sound(&file);
    let db = echo_catalog::open_catalog(&dir.join("catalog.sqlite")).unwrap();
    let (asset, saved, original_assembly) = db
        .with_transaction(|tx| -> std::result::Result<_, echo_catalog::CatalogError> {
            let RegisterAsset::Created(a) = echo_catalog::register_asset(
                tx,
                &AssetRegistrationInput {
                    content_hash: echo_core::hash_file(&file).unwrap(),
                    path: &file,
                    size_bytes: fs::metadata(&file).unwrap().len(),
                    codec: Some("pcm_s16le"),
                    duration_millis: Some(100),
                    recorded_at_millis: None,
                    imported_at_millis: 1,
                },
            )?
            else {
                panic!("new fixture");
            };
            let graph = AdjustmentGraph::new(
                100,
                0,
                100,
                0,
                0,
                AdjustmentEffects::new(
                    FadeCurves::new(FadeCurve::Linear, FadeCurve::Linear),
                    -100,
                    0,
                ),
            )
            .unwrap();
            let saved = echo_catalog::record_adjustment_graph(tx, a.id, graph, 2)?;
            echo_catalog::record_source_disclosure(
                tx,
                a.id,
                0,
                &[SourceDisclosureSpan {
                    kind: SourceDisclosureKind::AiGenerated,
                    start_millis: 0,
                    end_millis: 100,
                    note: "fixture".into(),
                }],
                3,
            )?;
            let clip = AssemblyClip::new(
                AssemblyClipId::new(),
                a.id,
                saved.revision_id,
                10,
                80,
                30,
                0,
                0,
                0,
                0,
                FadeCurve::Linear,
                FadeCurve::Linear,
                false,
            )
            .unwrap();
            let track = AssemblyTrack::new(
                AssemblyTrackId::new(),
                "Voice".into(),
                0,
                0,
                false,
                false,
                vec![clip],
            )
            .unwrap();
            let assembly = SoundAssembly::new(
                SoundAssemblyId::new(),
                "Original assembly".into(),
                AssemblyMaster::standard(),
                vec![track],
            )
            .unwrap();
            let original_assembly = echo_catalog::record_sound_assembly(tx, &assembly, 4)?;
            Ok((a, saved, original_assembly))
        })
        .unwrap();
    let original_bytes = fs::read(&file).unwrap();
    let catalog = dir.join("catalog.sqlite");
    let cache = dir.join("cache");
    fs::create_dir(&cache).unwrap();
    let handoffs = dir.join("wave-handoffs");
    fs::create_dir(&handoffs).unwrap();
    for assembly in [false, true] {
        let result_dir = handoffs.join(if assembly { "multi" } else { "single" });
        fs::create_dir(&result_dir).unwrap();
        let request = if assembly {
            serde_json::json!({"sources":[],"assembly_id":original_assembly.assembly.id(),"assembly_revision":original_assembly.revision_id,"name":"Fixture"})
        } else {
            serde_json::json!({"sources":[{"id":asset.id,"revision":saved.revision_id}],"name":"Fixture"})
        };
        let project = export_wave_project(
            catalog.to_str().unwrap(),
            cache.to_str().unwrap(),
            result_dir.to_str().unwrap(),
            &request.to_string(),
        )
        .unwrap();
        let history = db
            .with_transaction(|tx| echo_catalog::recent_wave_editing_copies(tx, 0))
            .unwrap();
        let copy = history
            .iter()
            .find(|copy| dir.join(&copy.project_path) == Path::new(&project))
            .unwrap();
        let expected = if assembly {
            WaveReturnSource::Assembly {
                id: original_assembly.assembly.id(),
                revision: original_assembly.revision_id,
            }
        } else {
            WaveReturnSource::Recording {
                id: asset.id,
                revision: saved.revision_id,
            }
        };
        assert_eq!(copy.sources, vec![expected]);
        assert_eq!(history.len(), if assembly { 2 } else { 1 });
        let work = result_dir.join("reopened");
        editor_project::open(Path::new(&project), &work).unwrap();
        let session = open(&work).unwrap();
        session
            .catalog
            .with_transaction(
                |tx| -> std::result::Result<(), echo_catalog::CatalogError> {
                    let sources = echo_catalog::list_assets(tx)?;
                    assert_eq!(sources.len(), 1);
                    let copy = &sources[0];
                    assert_ne!(copy.id, asset.id);
                    assert_eq!(copy.original.content_hash, asset.original.content_hash);
                    assert_eq!(
                        fs::read(work.join(&copy.original.path)).unwrap(),
                        original_bytes
                    );
                    assert_eq!(
                        echo_catalog::latest_adjustment_graph(tx, copy.id)?
                            .unwrap()
                            .graph,
                        saved.graph
                    );
                    assert!(
                        echo_catalog::asset_source_disclosure(tx, copy.id)?.has_generated_source()
                    );
                    let assemblies = echo_catalog::list_sound_assemblies(tx)?;
                    if assembly {
                        assert_eq!(assemblies.len(), 1);
                        assert_ne!(assemblies[0].assembly_id, original_assembly.assembly.id());
                        let fresh =
                            echo_catalog::latest_sound_assembly(tx, assemblies[0].assembly_id)?
                                .unwrap();
                        let clip = &fresh.assembly.tracks()[0].clips()[0];
                        assert_eq!(clip.asset_id(), copy.id);
                        assert_eq!(
                            (
                                clip.source_start_millis(),
                                clip.source_end_millis(),
                                clip.timeline_start_millis()
                            ),
                            (10, 80, 30)
                        );
                    } else {
                        assert!(assemblies.is_empty());
                    }
                    assert_eq!(
                        tx.query_row("SELECT COUNT(*) FROM jobs", [], |r| r.get::<_, i64>(0))?,
                        0
                    );
                    assert!(echo_catalog::recent_wave_editing_copies(tx, 0)?.is_empty());
                    Ok(())
                },
            )
            .unwrap();
    }
    assert_eq!(fs::read(file).unwrap(), original_bytes);
    assert_eq!(
        db.with_transaction(echo_catalog::list_assets)
            .unwrap()
            .len(),
        1
    );
    drop(db);
    fs::remove_dir_all(dir).unwrap();
}
