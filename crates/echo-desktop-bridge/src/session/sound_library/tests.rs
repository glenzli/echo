use std::path::Path;

use echo_catalog::{
    AssetRegistrationInput, RegisterAsset, WaveListeningEdition, WaveListeningProject,
    bind_wave_listening_project, mark_asset_missing, register_asset, save_wave_listening_project,
    set_sound_membership,
};
use echo_domain::ContentHash;
use uuid::Uuid;

use crate::session::open_session;

#[test]
fn scoped_browse_preserves_the_selected_wave_edition_and_explicit_sources() {
    let root = tempfile::tempdir().expect("temporary library");
    let session = open_session(
        root.path()
            .join("catalog.sqlite")
            .to_str()
            .expect("catalog path"),
        root.path().join("cache").to_str().expect("cache path"),
    )
    .expect("open session");
    let (material, memory, preview) = session
        .catalog()
        .with_transaction(|tx| {
            let register = |name, byte: u8| {
                let entry = register_asset(
                    tx,
                    &AssetRegistrationInput {
                        content_hash: ContentHash::new([byte; 32]),
                        path: &root.path().join(name),
                        size_bytes: 100,
                        codec: Some("wav"),
                        duration_millis: Some(u64::from(byte) * 1000),
                        recorded_at_millis: None,
                        imported_at_millis: i64::from(byte),
                    },
                )?;
                let asset = match entry {
                    RegisterAsset::Created(asset) | RegisterAsset::Existed(asset) => asset,
                };
                Ok::<_, echo_catalog::CatalogError>(asset.id)
            };
            let material = register("source.wav", 1)?;
            let memory = register("memory.wav", 2)?;
            let preview = register("preview.wav", 3)?;
            set_sound_membership(tx, &material.to_string(), false, true, "voice")?;
            set_sound_membership(tx, &preview.to_string(), false, false, "")?;
            mark_asset_missing(tx, &material.to_string())?;
            let project = WaveListeningProject {
                id: Uuid::now_v7(),
                sound: Some(material),
                path: root.path().join("edit.wave"),
                label: "Edited sound".into(),
                sources: Vec::new(),
                memory: false,
                retain_project: true,
                attempt: Uuid::now_v7(),
                waiting: true,
                activate_on_finish: true,
                error: String::new(),
                selected: Some(WaveListeningEdition {
                    id: Uuid::now_v7(),
                    asset: preview,
                    project_hash: ContentHash::new([4; 32]),
                    project_path: Some(root.path().join("previous.wave")),
                    retain_project: true,
                    created_at_millis: 4,
                }),
            };
            save_wave_listening_project(tx, &project)?;
            bind_wave_listening_project(tx, &project)?;
            Ok::<_, echo_catalog::CatalogError>((material, memory, preview))
        })
        .expect("register sources");

    let materials = session
        .list_source_assets("materials", &[])
        .expect("material collection");
    assert_eq!(materials.len(), 1);
    let row = &materials[0];
    assert_eq!(row.id, material.to_string());
    assert_eq!(row.playback_asset_id, preview.to_string());
    assert!(Path::new(&row.display_path).ends_with("source.wav"));
    assert!(Path::new(&row.path).ends_with("preview.wav"));
    assert_eq!(row.path_status, "present");
    assert_eq!(row.duration_millis, 3000);
    assert!(Path::new(&row.wave_project_path).ends_with("previous.wave"));
    assert!(row.wave_project_linked && row.wave_listening_waiting);

    let focused = session
        .list_source_assets("materials", &[memory.to_string()])
        .expect("material collection and explicitly revealed source");
    let order: Vec<_> = focused.iter().map(|row| row.id.clone()).collect();
    assert_eq!(order, [memory.to_string(), material.to_string()]);
    assert!(!focused[0].in_materials && focused[1].in_materials);

    let memories = session
        .list_source_assets("memories", &[])
        .expect("memory collection");
    assert_eq!(memories.len(), 1);
    assert_eq!(memories[0].id, memory.to_string());
    let project = session
        .list_source_assets("project", &[material.to_string(), material.to_string()])
        .expect("project collection");
    assert_eq!(project.len(), 1);
    assert_eq!(project[0].playback_asset_id, preview.to_string());
    assert!(
        session
            .list_source_assets("project", &[])
            .unwrap()
            .is_empty()
    );

    assert!(session.missing_recording_paths().unwrap().is_empty());
    let navigation = session.revisit_navigation(100, true).unwrap();
    assert_eq!(navigation.all, 1);
    assert_eq!(navigation.missing, 0);
    assert_eq!(navigation.first_asset_id, memory.to_string());
    assert_eq!(navigation.memory_ids, [memory.to_string()]);

    session
        .catalog()
        .with_transaction(|tx| {
            mark_asset_missing(tx, &preview.to_string())?;
            set_sound_membership(tx, &material.to_string(), true, true, "voice")
        })
        .unwrap();
    let missing = session.missing_recording_paths().unwrap();
    let full: Vec<_> = session
        .list_assets()
        .unwrap()
        .into_iter()
        .filter(|asset| asset.path_status == "missing")
        .map(|asset| asset.path)
        .collect();
    assert_eq!(missing, full);
    assert_eq!(missing, vec![row.path.clone(); 2]);
    let navigation = session.revisit_navigation(100, false).unwrap();
    assert_eq!((navigation.all, navigation.missing), (2, 1));
    assert!(navigation.memory_ids.is_empty());
    let search_json = super::memory_search_records_json_for_path(session.catalog_path()).unwrap();
    let search: Vec<serde_json::Value> = serde_json::from_str(&search_json).unwrap();
    let details = session.list_source_assets("memories", &[]).unwrap();
    assert_eq!(search.len(), details.len());
    for (hit, detail) in search.iter().zip(&details) {
        assert_eq!(hit["id"], detail.id);
        assert_eq!(hit["displayPath"], detail.display_path);
        assert_eq!(hit["path"], detail.path);
        assert_eq!(hit["pathStatus"], detail.path_status);
        assert_eq!(hit["durationMillis"], detail.duration_millis);
        assert_eq!(hit["analysisState"], detail.analysis_state);
        assert_eq!(hit["sourceTitle"], detail.source_title);
        assert_eq!(hit["textPreview"], detail.text_preview);
        assert_eq!(hit["liked"], detail.liked);
        assert_eq!(hit["keywords"], serde_json::json!(detail.keywords));
    }
}
