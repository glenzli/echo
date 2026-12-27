use super::*;

#[test]
fn owned_material_survives_external_deletion_and_reimport_preserves_memory_membership() {
    let root = std::env::temp_dir().join(format!("echo-material-{}", echo_domain::AssetId::new()));
    fs::create_dir_all(&root).unwrap();
    let path = root.join("field.wav");
    let mut bytes = b"RIFF".to_vec();
    bytes.extend(2036u32.to_le_bytes());
    bytes.extend(b"WAVEfmt ");
    bytes.extend(16u32.to_le_bytes());
    bytes.extend(1u16.to_le_bytes());
    bytes.extend(1u16.to_le_bytes());
    bytes.extend(1000u32.to_le_bytes());
    bytes.extend(2000u32.to_le_bytes());
    bytes.extend(2u16.to_le_bytes());
    bytes.extend(16u16.to_le_bytes());
    bytes.extend(b"data");
    bytes.extend(2000u32.to_le_bytes());
    bytes.extend(vec![0; 2000]);
    fs::write(&path, bytes).unwrap();
    let catalog = echo_catalog::open_catalog(&root.join("library/catalog.sqlite")).unwrap();
    let request = MaterialImportPayload {
        path: path.clone(),
        assembly_id: String::new(),
        collect_globally: true,
        collect_as_memory: false,
        preserve_existing_source: false,
        wave_return: None,
        wave_listening: None,
        category: "ambience".into(),
    };
    import_material(&catalog, &request).unwrap();
    let asset = catalog
        .with_transaction(echo_catalog::list_assets)
        .unwrap()
        .remove(0);
    assert_ne!(asset.original.path, path);
    catalog
        .with_transaction(|tx| {
            echo_catalog::set_sound_membership(tx, &asset.id.to_string(), true, true, "ambience")
        })
        .unwrap();
    import_material(&catalog, &request).unwrap();
    let collect = MaterialImportPayload {
        collect_globally: false,
        collect_as_memory: true,
        preserve_existing_source: true,
        ..request.clone()
    };
    import_material(&catalog, &collect).unwrap();
    fs::remove_file(path).unwrap();
    assert!(asset.original.path.is_file());
    let memberships = catalog
        .with_transaction(echo_catalog::sound_memberships)
        .unwrap();
    assert_eq!(memberships.len(), 1);
    assert!(memberships[&asset.id.to_string()].in_memory);
    assert!(memberships[&asset.id.to_string()].in_materials);
    drop(catalog);
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn wave_collection_creates_memory_and_preserves_an_existing_original_path() {
    let root = std::env::temp_dir().join(format!(
        "echo-wave-collection-{}",
        echo_domain::AssetId::new()
    ));
    fs::create_dir_all(&root).unwrap();
    let path = root.join("wave-export.wav");
    let mut bytes = b"RIFF".to_vec();
    bytes.extend(2036u32.to_le_bytes());
    bytes.extend(b"WAVEfmt ");
    bytes.extend(16u32.to_le_bytes());
    bytes.extend(1u16.to_le_bytes());
    bytes.extend(1u16.to_le_bytes());
    bytes.extend(1000u32.to_le_bytes());
    bytes.extend(2000u32.to_le_bytes());
    bytes.extend(2u16.to_le_bytes());
    bytes.extend(16u16.to_le_bytes());
    bytes.extend(b"data");
    bytes.extend(2000u32.to_le_bytes());
    bytes.extend(vec![1; 2000]);
    fs::write(&path, &bytes).unwrap();
    let catalog = echo_catalog::open_catalog(&root.join("library/catalog.sqlite")).unwrap();
    let mut request = MaterialImportPayload {
        path: path.clone(),
        assembly_id: String::new(),
        collect_globally: false,
        collect_as_memory: true,
        preserve_existing_source: true,
        category: String::new(),
        wave_return: None,
        wave_listening: None,
    };
    import_material(&catalog, &request).unwrap();
    let asset = catalog
        .with_transaction(echo_catalog::list_assets)
        .unwrap()
        .remove(0);
    let original_path = asset.original.path.clone();
    let memberships = catalog
        .with_transaction(echo_catalog::sound_memberships)
        .unwrap();
    assert!(memberships[&asset.id.to_string()].in_memory);
    assert!(!memberships[&asset.id.to_string()].in_materials);
    let second = root.join("copy.wav");
    fs::write(&second, &bytes).unwrap();
    request.path = second;
    request.collect_globally = true;
    request.collect_as_memory = false;
    let source = echo_catalog::WaveReturnSource::Recording {
        id: asset.id,
        revision: 0,
    };
    request.wave_return = Some(echo_catalog::WaveReturnEvidence {
        output_hash: asset.original.content_hash,
        sources: vec![source],
    });
    import_material(&catalog, &request).unwrap();
    let assets = catalog.with_transaction(echo_catalog::list_assets).unwrap();
    assert_eq!(assets.len(), 1);
    assert_eq!(assets[0].id, asset.id);
    assert_eq!(assets[0].original.path, original_path);
    let memberships = catalog
        .with_transaction(echo_catalog::sound_memberships)
        .unwrap();
    assert!(memberships[&asset.id.to_string()].in_memory);
    assert!(memberships[&asset.id.to_string()].in_materials);
    assert!(
        catalog
            .with_transaction(|tx| echo_catalog::related_wave_sounds(tx, asset.id, 0))
            .unwrap()
            .is_empty()
    );

    // An export changed after selection must not enter the library under the
    // user's association for the previous bytes.
    bytes[44] ^= 1;
    fs::write(&request.path, bytes).unwrap();
    assert!(import_material(&catalog, &request).is_err());
    assert_eq!(
        catalog
            .with_transaction(echo_catalog::list_assets)
            .unwrap()
            .len(),
        1
    );

    request.wave_return.as_mut().unwrap().output_hash = crate::hash_file(&request.path).unwrap();
    let evidence = request.wave_return.as_mut().unwrap();
    evidence
        .sources
        .push(echo_catalog::WaveReturnSource::Recording {
            id: asset.id,
            revision: i64::MAX,
        });
    assert!(import_material(&catalog, &request).is_err());
    assert_eq!(
        catalog
            .with_transaction(echo_catalog::list_assets)
            .unwrap()
            .len(),
        1
    );
    request.wave_return.as_mut().unwrap().sources.pop();
    import_material(&catalog, &request).unwrap();
    import_material(&catalog, &request).unwrap();
    let output = catalog
        .with_transaction(echo_catalog::list_assets)
        .unwrap()
        .into_iter()
        .find(|value| value.id != asset.id)
        .unwrap();

    // Reopen before reading both directions and the queued recognition job.
    drop(catalog);
    let catalog = echo_catalog::open_catalog(&root.join("library/catalog.sqlite")).unwrap();
    catalog
        .with_transaction(|tx| -> Result<(), echo_catalog::CatalogError> {
            let original_side = echo_catalog::related_wave_sounds(tx, asset.id, 0)?;
            assert_eq!(original_side.len(), 1);
            assert_eq!(original_side[0].id, output.id.to_string());
            assert!(!original_side[0].is_source);
            assert!(original_side[0].in_materials);
            let result_side = echo_catalog::related_wave_sounds(tx, output.id, 0)?;
            assert_eq!(result_side.len(), 1);
            assert_eq!(result_side[0].source, source);
            assert!(result_side[0].is_source);
            assert!(echo_catalog::job_by_id(tx, &format!("transcribe-{}", output.id))?.is_some());
            echo_catalog::remove_wave_return(tx, output.id, source)?;
            assert!(echo_catalog::related_wave_sounds(tx, asset.id, 0)?.is_empty());
            assert!(echo_catalog::related_wave_sounds(tx, output.id, 0)?.is_empty());
            assert_eq!(echo_catalog::list_assets(tx)?.len(), 2);
            Ok(())
        })
        .unwrap();
    assert!(output.original.path.is_file());
    assert!(original_path.is_file());
    drop(catalog);
    fs::remove_dir_all(root).unwrap();
}
