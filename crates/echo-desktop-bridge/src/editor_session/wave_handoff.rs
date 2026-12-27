//! Creates a portable editing copy of explicitly selected Library sources.
//! The original catalog supplies a bounded revision snapshot; Wave owns all
//! subsequent edits in a separate private project.
use super::wave_library::require_library;
use super::{import, open};
use crate::{editor_project, session::now_millis};
use echo_catalog::{
    AssetAdjustmentRevision, AssetLookup, ImpulseResponseRecord, RenderedSpectralWorkingCopy,
    SourceDisclosureRevision, WaveEditingCopy, WaveReturnSource,
};
use echo_domain::{AssetId, AudioAsset, SoundAssembly, SoundAssemblyId};
use rusqlite::Connection;
use serde::Deserialize;
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::Path,
};

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Request {
    sources: Vec<Source>,
    library_sound: Option<AssetId>,
    assembly_id: Option<SoundAssemblyId>,
    assembly_revision: Option<i64>,
    layout: Option<String>,
    name: String,
}
#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(deny_unknown_fields)]
struct Source {
    id: AssetId,
    revision: i64,
}
#[derive(Debug)]
struct Snapshot {
    assets: BTreeMap<AssetId, AudioAsset>,
    revisions: BTreeMap<(AssetId, i64), AssetAdjustmentRevision>,
    disclosures: BTreeMap<AssetId, SourceDisclosureRevision>,
    impulses: Vec<ImpulseResponseRecord>,
    spectral: Vec<RenderedSpectralWorkingCopy>,
    assembly: Option<SoundAssembly>,
}

type Result<T> = std::result::Result<T, String>;
fn mapped<T, E: std::fmt::Display>(value: std::result::Result<T, E>) -> Result<T> {
    value.map_err(|e| e.to_string())
}

fn snapshot(catalog: &str, request: &Request) -> Result<Snapshot> {
    // Read through a separate read-only transaction. Never copy the Library
    // database or its private analysis, notes, albums and unrelated assets.
    let mut db = mapped(Connection::open_with_flags(
        catalog,
        rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY,
    ))?;
    let tx = mapped(db.transaction())?;
    mapped(require_library(&tx))?;
    if let Some(sound) = request.library_sound {
        let is_selected_render = request.sources.len() == 1
            && mapped(echo_catalog::active_wave_listening_projects(&tx))?
                .into_iter()
                .any(|project| {
                    project.sound == Some(sound)
                        && project
                            .selected
                            .is_some_and(|edition| edition.asset == request.sources[0].id)
                });
        if !is_selected_render {
            return Err("the selected listening version is unavailable".into());
        }
    }
    let mut selected = BTreeSet::new();
    let assembly = match (request.assembly_id, request.assembly_revision) {
        (Some(id), Some(revision)) if request.sources.is_empty() && revision > 0 => {
            let revision = mapped(echo_catalog::sound_assembly_at_revision(&tx, id, revision))?
                .ok_or("saved assembly revision is unavailable")?;
            for clip in revision
                .assembly
                .tracks()
                .iter()
                .flat_map(|track| track.clips())
            {
                selected.insert((clip.asset_id(), clip.adjustment_revision_id()));
            }
            Some(revision.assembly)
        }
        (None, None) if !request.sources.is_empty() && request.sources.len() <= 256 => {
            for source in &request.sources {
                if source.revision < 0 {
                    return Err("invalid saved source revision".into());
                }
                selected.insert((source.id, source.revision));
            }
            None
        }
        _ => return Err("choose a saved assembly or selected sources".into()),
    };
    let mut s = Snapshot {
        assets: BTreeMap::new(),
        revisions: BTreeMap::new(),
        disclosures: BTreeMap::new(),
        impulses: Vec::new(),
        spectral: Vec::new(),
        assembly,
    };
    let mut ir_ids = BTreeSet::new();
    for (id, revision) in selected {
        if let std::collections::btree_map::Entry::Vacant(entry) = s.assets.entry(id) {
            let AssetLookup::Found(asset) = mapped(echo_catalog::find_by_id(&tx, id))? else {
                return Err("selected audio is unavailable".into());
            };
            if !asset.original.path.is_absolute() {
                return Err("selected audio has no absolute source path".into());
            }
            entry.insert(asset);
            if let Some(disclosure) = mapped(echo_catalog::asset_source_disclosure(&tx, id))?
                .sources
                .into_iter()
                .next()
            {
                s.disclosures.insert(id, disclosure);
            }
            if s.assembly.is_none() && request.layout.is_none() {
                s.spectral.extend(
                    mapped(echo_catalog::list_rendered_spectral_working_copies(&tx, id))?
                        .into_iter()
                        .filter(|copy| copy.parent_adjustment_revision_id == revision),
                );
            }
        }
        if revision > 0 {
            let graph = mapped(echo_catalog::adjustment_graph_at_revision(
                &tx, id, revision,
            ))?
            .ok_or("selected adjustment revision is unavailable")?;
            if let Some(selection) = graph.graph.space().impulse_response {
                ir_ids.insert(selection.import_id);
            }
            s.revisions.insert((id, revision), graph);
        }
    }
    if !ir_ids.is_empty() {
        s.impulses = mapped(echo_catalog::list_impulse_responses(&tx))?
            .into_iter()
            .filter(|ir| ir_ids.contains(&ir.import_id))
            .collect();
        if s.impulses.len() != ir_ids.len() {
            return Err("an adjustment's impulse response is unavailable".into());
        }
    }
    mapped(tx.commit())?;
    Ok(s)
}

fn copy_impulses(
    s: &Snapshot,
    source_root: &Path,
    source_cache: &Path,
    root: &Path,
    session: &crate::session::LibrarySession,
) -> Result<()> {
    if s.impulses.is_empty() {
        return Ok(());
    }
    let library = mapped(echo_ir::IrSourceStore::open(
        &source_root.join("impulse-responses"),
    ))?;
    let owned = mapped(echo_ir::IrSourceStore::open(
        &root.join("impulse-responses"),
    ))?;
    let cache = mapped(echo_cache::open_blob_store(&root.join("cache")))?;
    for record in &s.impulses {
        let source = mapped(library.verify_source(record.source_hash, record.source_size_bytes))?;
        let copied = mapped(owned.store_source(&source))?;
        if copied.source_hash != record.source_hash
            || copied.source_size_bytes != record.source_size_bytes
        {
            return Err("impulse response changed while copying".into());
        }
        let prepared = echo_cache::blob_path(source_cache, &record.prepared_hash);
        if prepared.is_file() {
            let (blob, _) = mapped(echo_cache::put_file(
                &cache,
                echo_cache::BlobRole::ImpulseResponsePreparation,
                &prepared,
            ))?;
            if blob.content_hash != record.prepared_hash
                || blob.size_bytes != record.prepared_size_bytes
            {
                return Err("prepared impulse response changed while copying".into());
            }
        } else {
            let pipeline = mapped(echo_ir::IrImportPipeline::open(
                &root.join("impulse-responses"),
                &root.join("cache"),
            ))?;
            let layout = match record.layout {
                echo_catalog::ImpulseResponseLayout::TrueStereoLlLrRlRr => {
                    echo_ir::ImpulseResponsePreparationLayout::TrueStereoLlLrRlRr
                }
                _ => echo_ir::ImpulseResponsePreparationLayout::MonoOrStereo,
            };
            let rebuilt = mapped(pipeline.prepare_owned_source_with_layout(&copied, layout))?;
            if rebuilt.prepared_hash != record.prepared_hash
                || rebuilt.size_bytes != record.prepared_size_bytes
            {
                return Err(
                    "prepared impulse response no longer matches its saved identity".into(),
                );
            }
        }
        let mut record = record.clone();
        record.original_path = owned
            .source_path(record.source_hash)
            .strip_prefix(root)
            .map_err(|e| e.to_string())?
            .to_string_lossy()
            .into_owned();
        mapped(
            session
                .catalog
                .with_transaction(|tx| echo_catalog::record_impulse_response(tx, &record)),
        )?;
    }
    Ok(())
}

fn copy_sources(
    s: &Snapshot,
    root: &Path,
    session: &crate::session::LibrarySession,
) -> Result<BTreeMap<AssetId, AssetId>> {
    let mut ids = BTreeMap::new();
    for asset in s.assets.values() {
        let original = &asset.original;
        let id: AssetId = mapped(import(root, &original.path)?.parse())?;
        mapped(session.catalog.with_transaction(
            |tx| -> std::result::Result<(), echo_catalog::CatalogError> {
                let AssetLookup::Found(copied) = echo_catalog::find_by_id(tx, id)? else {
                    return Err(catalog_error("imported source is unavailable"));
                };
                if copied.original.content_hash != original.content_hash
                    || copied.original.size_bytes != original.size_bytes
                    || original.duration_millis.is_some()
                        && copied.original.duration_millis != original.duration_millis
                {
                    return Err(catalog_error("selected audio changed while copying"));
                }
                if let Some(disclosure) = s.disclosures.get(&asset.id) {
                    if let Some(receipt) = &disclosure.generation {
                        echo_catalog::record_generated_audio(tx, id, receipt)?;
                    } else {
                        echo_catalog::record_source_disclosure(
                            tx,
                            id,
                            0,
                            &disclosure.spans,
                            now_millis(),
                        )?;
                    }
                }
                Ok(())
            },
        ))?;
        ids.insert(asset.id, id);
    }
    Ok(ids)
}
fn catalog_error(message: &str) -> echo_catalog::CatalogError {
    echo_catalog::CatalogError::new(echo_catalog::CatalogErrorKind::Other, message)
}
fn copy_adjustments(
    s: &Snapshot,
    ids: &BTreeMap<AssetId, AssetId>,
    session: &crate::session::LibrarySession,
) -> Result<BTreeMap<(AssetId, i64), i64>> {
    mapped(session.catalog.with_transaction(
        |tx| -> std::result::Result<_, echo_catalog::CatalogError> {
            let mut revisions = BTreeMap::new();
            for (&(old, revision), saved) in &s.revisions {
                let value = echo_catalog::record_adjustment_graph(
                    tx,
                    ids[&old],
                    saved.graph.clone(),
                    saved.created_at_millis,
                )?;
                revisions.insert((old, revision), value.revision_id);
            }
            Ok(revisions)
        },
    ))
}
fn copy_spectral(
    s: &Snapshot,
    ids: &BTreeMap<AssetId, AssetId>,
    revisions: &BTreeMap<(AssetId, i64), i64>,
    session: &crate::session::LibrarySession,
    source_cache: &Path,
    root: &Path,
) -> Result<()> {
    if s.spectral.is_empty() {
        return Ok(());
    }
    let cache = mapped(echo_cache::open_blob_store(&root.join("cache")))?;
    for copy in &s.spectral {
        let source_id = ids[&copy.asset_id];
        let parent = revisions
            .get(&(copy.asset_id, copy.parent_adjustment_revision_id))
            .copied()
            .unwrap_or(0);
        for hash in [
            copy.parent_render_content_hash,
            copy.working_render_content_hash,
        ] {
            let source = echo_cache::blob_path(source_cache, &hash);
            let (blob, _) = mapped(echo_cache::put_file(
                &cache,
                echo_cache::BlobRole::RenderProxy,
                &source,
            ))?;
            if blob.content_hash != hash {
                return Err("spectral working copy changed while copying".into());
            }
        }
        mapped(session.catalog.with_transaction(|tx|->std::result::Result<(),echo_catalog::CatalogError>{
            tx.execute("INSERT INTO rendered_spectral_working_copies (asset_id,parent_adjustment_revision_id,parent_render_content_hash,working_render_content_hash,manifest_schema_version,tile_manifest_json,tool_version,enabled,created_at_millis) VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9)",
                rusqlite::params![source_id.to_string(),(parent>0).then_some(parent),copy.parent_render_content_hash.to_string(),copy.working_render_content_hash.to_string(),copy.manifest_schema_version,copy.tile_manifest_json,copy.tool_version,copy.enabled,copy.created_at_millis])?;
            Ok(())
        }))?;
    }
    Ok(())
}

fn copied_assembly(
    original: &SoundAssembly,
    ids: &BTreeMap<AssetId, AssetId>,
    revisions: &BTreeMap<(AssetId, i64), i64>,
) -> Result<SoundAssembly> {
    // Preserve the complete serialized geometry (envelopes, fades, marker and
    // mix settings) while rebinding only the source identities and revisions.
    let mut document = mapped(serde_json::to_value(original))?;
    document["id"] = mapped(serde_json::to_value(SoundAssemblyId::new()))?;
    for (row, track) in document["tracks"]
        .as_array_mut()
        .ok_or("invalid source assembly")?
        .iter_mut()
        .zip(original.tracks())
    {
        for (value, clip) in row["clips"]
            .as_array_mut()
            .ok_or("invalid source clips")?
            .iter_mut()
            .zip(track.clips())
        {
            value["assetId"] = mapped(serde_json::to_value(ids[&clip.asset_id()]))?;
            let revision = if clip.adjustment_revision_id() == 0 {
                0
            } else {
                revisions[&(clip.asset_id(), clip.adjustment_revision_id())]
            };
            value["adjustmentRevisionId"] = serde_json::json!(revision);
        }
    }
    let document: SoundAssembly = mapped(serde_json::from_value(document))?;
    mapped(document.validate())?;
    Ok(document)
}

fn populate(
    s: Snapshot,
    request: &Request,
    root: &Path,
    source_root: &Path,
    source_cache: &Path,
) -> Result<()> {
    let session = open(root)?;
    copy_impulses(&s, source_root, source_cache, root, &session)?;
    let ids = copy_sources(&s, root, &session)?;
    let revisions = copy_adjustments(&s, &ids, &session)?;
    copy_spectral(&s, &ids, &revisions, &session, source_cache, root)?;
    if let Some(original) = &s.assembly {
        let doc = copied_assembly(original, &ids, &revisions)?;
        mapped(
            session
                .catalog
                .with_transaction(|tx| echo_catalog::record_sound_assembly(tx, &doc, now_millis())),
        )?;
    } else if let Some(layout) = &request.layout {
        let selected = request
            .sources
            .iter()
            .map(|source| ids[&source.id].to_string())
            .collect::<Vec<_>>();
        let layout = match layout.as_str() {
            "sequence" => 0,
            "layered" => 1,
            _ => return Err("unknown arrangement layout".into()),
        };
        mapped(session.create_sound_assembly(&request.name, &selected, layout))?;
    }
    Ok(())
}

/// Reads the exact selected saved revisions and writes an independent package
/// in an owner-created directory. A separate Wave process can open this file.
/// # Errors
/// Returns a diagnostic for missing or changed media, invalid revisions or I/O.
pub fn export_wave_project(
    catalog: &str,
    cache: &str,
    directory: &str,
    request: &str,
) -> Result<String> {
    let request: Request = mapped(serde_json::from_str(request))?;
    let directory = Path::new(directory);
    if !directory.is_absolute()
        || !mapped(fs::symlink_metadata(directory))?
            .file_type()
            .is_dir()
        || mapped(fs::read_dir(directory))?.next().is_some()
    {
        return Err("Wave handoff requires a new empty private directory".into());
    }
    let snapshot = snapshot(catalog, &request)?;
    let library_root = mapped(
        Path::new(catalog)
            .parent()
            .ok_or("Library has no storage directory")?
            .canonicalize(),
    )?;
    let directory = mapped(directory.canonicalize())?;
    if directory.parent() != Some(library_root.join("wave-handoffs").as_path()) {
        return Err("Wave copy must be prepared inside the library's handoff directory".into());
    }
    let workspace = directory.join("work");
    let destination = directory.join("Editing copy.wave");
    let record = editing_copy(
        &request,
        &snapshot,
        mapped(destination.strip_prefix(&library_root))?,
    );
    let outcome = (|| {
        populate(
            snapshot,
            &request,
            &workspace,
            &library_root,
            Path::new(cache),
        )?;
        editor_project::save_handoff_candidate(&workspace, &destination)?;
        editor_project::verify_saved_project(&destination)?;
        let db = mapped(echo_catalog::open_catalog(Path::new(catalog)))?;
        mapped(db.with_transaction(|tx| echo_catalog::record_wave_editing_copy(tx, &record)))?;
        Ok(destination.to_string_lossy().into_owned())
    })();
    if workspace.exists() {
        let _ = fs::remove_dir_all(&workspace);
    }
    outcome
}

fn editing_copy(request: &Request, snapshot: &Snapshot, path: &Path) -> WaveEditingCopy {
    let (label, sources) = if let Some(assembly) = &snapshot.assembly {
        (
            assembly.name().to_owned(),
            vec![WaveReturnSource::Assembly {
                id: assembly.id(),
                revision: request
                    .assembly_revision
                    .expect("validated saved assembly revision"),
            }],
        )
    } else {
        let label = request
            .sources
            .first()
            .and_then(|first| snapshot.assets[&first.id].original.path.file_name())
            .map_or_else(
                || request.name.clone(),
                |name| name.to_string_lossy().into_owned(),
            );
        let sources = request
            .sources
            .iter()
            .map(|source| WaveReturnSource::Recording {
                id: source.id,
                revision: source.revision,
            })
            .collect();
        (label, sources)
    };
    WaveEditingCopy {
        id: uuid::Uuid::now_v7(),
        label,
        created_at_millis: now_millis(),
        project_path: path.to_owned(),
        library_sound: request.library_sound,
        sources,
    }
}

#[cfg(test)]
mod tests;
