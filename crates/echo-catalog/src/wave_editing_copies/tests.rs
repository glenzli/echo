use super::*;
use echo_domain::AssetId;

#[test]
fn bounded_history_retains_older_copies_and_rejects_changed_receipts() {
    let root = std::env::temp_dir().join(format!("wave-copy-history-{}", Uuid::now_v7()));
    let catalog = crate::open_catalog(&root.join("library.sqlite")).unwrap();
    let source = WaveReturnSource::Recording {
        id: AssetId::new(),
        revision: 0,
    };

    catalog
        .with_transaction(|tx| -> Result<(), CatalogError> {
            let original = WaveEditingCopy {
                id: Uuid::now_v7(),
                label: "First recording".into(),
                created_at_millis: 1,
                project_path: "wave-handoffs/project-old/Editing copy.echo".into(),
                library_sound: None,
                sources: vec![source],
            };
            record_wave_editing_copy(tx, &original)?;
            for number in 2..=33 {
                record_wave_editing_copy(
                    tx,
                    &WaveEditingCopy {
                        id: Uuid::now_v7(),
                        created_at_millis: number,
                        project_path: format!("wave-handoffs/project-{number}/Editing copy.echo")
                            .into(),
                        ..original.clone()
                    },
                )?;
            }
            let recent = recent_wave_editing_copies(tx, 0)?;
            assert_eq!(recent.len(), 32);
            assert_eq!(recent[0].created_at_millis, 33);
            assert_eq!(recent_wave_editing_copies(tx, 32)?, vec![original.clone()]);
            assert_eq!(
                wave_editing_copy_at_path(tx, &original.project_path)?,
                Some(original.clone())
            );

            let changed = WaveEditingCopy {
                label: "Other recording".into(),
                ..original.clone()
            };
            assert!(record_wave_editing_copy(tx, &changed).is_err());
            let outside = WaveEditingCopy {
                id: Uuid::now_v7(),
                project_path: "wave-handoffs/../Editing copy.echo".into(),
                ..original.clone()
            };
            assert!(record_wave_editing_copy(tx, &outside).is_err());
            assert_eq!(wave_editing_copy(tx, original.id)?, Some(original));
            Ok(())
        })
        .unwrap();
    drop(catalog);
    std::fs::remove_dir_all(root).unwrap();
}
