use super::*;
use crate::{AssetRegistrationInput, RegisterAsset, register_asset};

#[test]
fn superseded_attempt_preserves_default_and_user_can_select_older_edition() {
    let dir = std::env::temp_dir().join(format!("echo-wave-listening-{}", Uuid::now_v7()));
    let catalog = crate::open_catalog(&dir.join("catalog.sqlite")).unwrap();
    catalog
        .with_transaction(|tx| {
            let hash: ContentHash = "ac".repeat(32).parse().unwrap();
            let RegisterAsset::Created(asset) = register_asset(
                tx,
                &AssetRegistrationInput {
                    path: &dir.join("rendered.wav"),
                    content_hash: hash,
                    size_bytes: 44,
                    codec: Some("pcm_s24le"),
                    duration_millis: Some(100),
                    recorded_at_millis: None,
                    imported_at_millis: 1,
                },
            )?
            else {
                panic!("expected fresh asset")
            };
            let id = Uuid::now_v7();
            let first = Uuid::now_v7();
            let older = Uuid::now_v7();
            let current = Uuid::now_v7();
            let mut project = WaveListeningProject {
                id,
                sound: Some(asset.id),
                path: dir.join("Scene.wave"),
                label: "Scene".into(),
                sources: Vec::new(),
                memory: true,
                retain_project: true,
                attempt: first,
                waiting: true,
                activate_on_finish: true,
                error: String::new(),
                selected: None,
            };
            save_wave_listening_project(tx, &project)?;
            let complete = |attempt, byte: &str, now| {
                complete_wave_listening(
                    tx,
                    &WaveListeningCompletion {
                        project: id,
                        attempt,
                        project_hash: byte.repeat(32).parse().unwrap(),
                        audio_hash: hash,
                    },
                    asset.id,
                    now,
                )
            };
            complete(first, "01", 2)?;
            project = wave_listening_project(tx, id)?;
            project.waiting = true;
            project.attempt = current;
            save_wave_listening_project(tx, &project)?;
            assert!(complete(older, "02", 3).is_err());
            assert_eq!(wave_listening_project(tx, id)?.selected.unwrap().id, first);
            complete(current, "03", 4)?;
            assert!(!wave_listening_project(tx, id)?.waiting);
            assert_eq!(
                wave_listening_project(tx, id)?.selected.unwrap().id,
                current
            );
            assert_eq!(wave_listening_editions(tx, id, 0)?.len(), 2);
            select_wave_listening_edition(tx, id, first)?;
            assert_eq!(wave_listening_project(tx, id)?.selected.unwrap().id, first);
            Ok::<_, CatalogError>(())
        })
        .unwrap();
    drop(catalog);
    std::fs::remove_dir_all(dir).unwrap();
}
