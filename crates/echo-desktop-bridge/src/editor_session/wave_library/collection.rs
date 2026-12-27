//! Explicit collection of Wave exports through Echo's owned-media queue.
use std::path::Path;

use echo_catalog::{
    CatalogError, JobKind, JobState, MaterialImportPayload, WaveReturnEvidence, WaveReturnSource,
};
use serde::Serialize;

use super::{encode, history, mapped, read_library, require_library};
use crate::session::now_millis;

pub(super) fn queue_wave_collection(
    catalog: &str,
    path: &str,
    memory: bool,
    sources: &str,
    editing_copy: &str,
) -> Result<String, String> {
    let path = Path::new(path);
    if !path.is_absolute() || !path.is_file() {
        return Err("choose an available local audio file".into());
    }
    let mut sources: Vec<WaveReturnSource> = mapped(serde_json::from_str(sources))?;
    if !editing_copy.is_empty() {
        if !sources.is_empty() {
            return Err("choose one origin for the Wave return".into());
        }
        sources = history::find_copy(catalog, editing_copy)?.sources;
    }
    if sources.len() > 256 {
        return Err("choose at most 256 library source versions".into());
    }
    let wave_return = if sources.is_empty() {
        None
    } else {
        Some(WaveReturnEvidence {
            output_hash: mapped(echo_core::hash_file(path))?,
            sources,
        })
    };
    let request = MaterialImportPayload {
        path: path.to_owned(),
        assembly_id: String::new(),
        collect_globally: !memory,
        collect_as_memory: memory,
        preserve_existing_source: true,
        wave_return,
        wave_listening: None,
        category: String::new(),
    };
    mapped(request.validate())?;
    let payload = mapped(serde_json::to_value(&request))?;
    let db = mapped(echo_catalog::open_catalog(Path::new(catalog)))?;
    let id = format!("wave-collect-{}", uuid::Uuid::now_v7());
    mapped(db.with_transaction(|tx| -> Result<(), CatalogError> {
        require_library(tx)?;
        if let Some(evidence) = &request.wave_return {
            evidence.verify_sources(tx)?;
        }
        echo_catalog::enqueue_job(tx, &id, JobKind::ImportMaterial, &payload, now_millis())
    }))?;
    Ok(id)
}

#[derive(Serialize)]
struct CollectionStatus {
    state: &'static str,
    error: Option<String>,
}

pub(super) fn wave_collection_status(catalog: &str, ids: &str) -> Result<String, String> {
    let ids: Vec<String> = mapped(serde_json::from_str(ids))?;
    read_library(catalog, |tx| {
        let rows = ids
            .iter()
            .map(|id| {
                let job = echo_catalog::job_by_id(tx, id)?;
                Ok(match job {
                    Some(job)
                        if job.kind == JobKind::ImportMaterial
                            && id.starts_with("wave-collect-") =>
                    {
                        CollectionStatus {
                            state: match job.state {
                                JobState::Pending | JobState::Running => "pending",
                                JobState::Done => "done",
                                JobState::Failed | JobState::Cancelled => "failed",
                            },
                            error: job.error,
                        }
                    }
                    _ => CollectionStatus {
                        state: "failed",
                        error: None,
                    },
                })
            })
            .collect::<Result<Vec<_>, CatalogError>>()?;
        encode(&rows)
    })
}

pub(super) fn related_wave_sounds(
    catalog: &str,
    sound: &str,
    offset: u32,
) -> Result<String, String> {
    let sound = mapped(sound.parse())?;
    read_library(catalog, |tx| {
        encode(&echo_catalog::related_wave_sounds(tx, sound, offset)?)
    })
}

pub(super) fn remove_wave_return(catalog: &str, result: &str, source: &str) -> Result<(), String> {
    let result = mapped(result.parse())?;
    let source = mapped(serde_json::from_str(source))?;
    let db = mapped(echo_catalog::open_catalog(Path::new(catalog)))?;
    mapped(db.with_transaction(|tx| -> Result<(), CatalogError> {
        require_library(tx)?;
        echo_catalog::remove_wave_return(tx, result, source)
    }))
}

#[cfg(test)]
mod tests;
