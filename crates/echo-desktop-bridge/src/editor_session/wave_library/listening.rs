//! Admissions, render attempts and version selection for Echo's Wave listening workflow.
use std::path::Path;

use echo_catalog::{
    Catalog, CatalogError, CatalogErrorKind, MaterialImportPayload, WaveListeningCompletion,
    WaveListeningProject, WaveReturnEvidence, WaveReturnSource, save_wave_listening_project,
    wave_editing_copy, wave_listening_project, wave_listening_projects,
};
use rusqlite::Transaction;
use serde::Deserialize;
use uuid::Uuid;

use super::{encode, mapped, read_library, require_library};

#[derive(Deserialize)]
struct Admission {
    path: String,
    project: Option<Uuid>,
    editing_copy: Option<Uuid>,
    #[serde(default)]
    sources: Vec<WaveReturnSource>,
    memory: bool,
    retain_project: bool,
}

fn invalid(message: &str) -> CatalogError {
    CatalogError::new(CatalogErrorKind::Constraint, message)
}

fn library(catalog: &str) -> Result<Catalog, String> {
    mapped(echo_catalog::open_catalog(Path::new(catalog)))
}

fn mutate<T>(
    catalog: &str,
    write: impl FnOnce(&Transaction<'_>) -> Result<T, CatalogError>,
) -> Result<T, String> {
    mapped(library(catalog)?.with_transaction(|tx| {
        require_library(tx)?;
        write(tx)
    }))
}

pub(super) fn begin_wave_listening(catalog: &str, request: &str) -> Result<String, String> {
    let Admission {
        path,
        project,
        editing_copy,
        sources,
        memory,
        retain_project,
    } = mapped(serde_json::from_str(request))?;
    let path = Path::new(&path);
    if !path.is_absolute()
        || !path.is_file()
        || !path
            .extension()
            .and_then(|value| value.to_str())
            .is_some_and(|ext| ext.eq_ignore_ascii_case("wave"))
    {
        return Err("choose an available saved .wave project".into());
    }
    let path = mapped(path.canonicalize())?;
    let root = mapped(
        Path::new(catalog)
            .parent()
            .ok_or("library has no storage directory")?
            .canonicalize(),
    )?;
    let label = path
        .file_stem()
        .map_or_else(String::new, |name| name.to_string_lossy().into_owned());
    mutate(catalog, |tx| {
        let copy = if let Some(id) = editing_copy {
            Some(wave_editing_copy(tx, id)?.ok_or_else(|| invalid("editing copy is unavailable"))?)
        } else if let Ok(relative) = path.strip_prefix(&root) {
            echo_catalog::wave_editing_copy_at_path(tx, relative)?
        } else {
            None
        };
        let (sources, library_sound) =
            copy.map_or((sources, None), |copy| (copy.sources, copy.library_sound));
        if sources.len() > 256 {
            return Err(invalid("choose at most 256 source versions"));
        }
        let sound = if library_sound.is_some() {
            library_sound
        } else if sources.len() == 1 {
            Some(match sources[0] {
                WaveReturnSource::Recording { id, .. } => id,
                WaveReturnSource::Assembly { id, .. } => id
                    .to_string()
                    .parse()
                    .map_err(|_| invalid("invalid source sound"))?,
            })
        } else {
            None
        };
        let previous = if let Some(id) = project {
            Some(wave_listening_project(tx, id)?)
        } else if sound.is_some() {
            echo_catalog::active_wave_listening_projects(tx)?
                .into_iter()
                .find(|row| row.sound == sound)
        } else {
            wave_listening_projects(tx)?
                .into_iter()
                .find(|row| row.path == path)
        };
        let record = WaveListeningProject {
            id: previous.as_ref().map_or_else(Uuid::now_v7, |row| row.id),
            sound: previous.as_ref().and_then(|row| row.sound).or(sound),
            path,
            label,
            sources: if sources.is_empty() {
                previous
                    .as_ref()
                    .map_or_else(Vec::new, |row| row.sources.clone())
            } else {
                sources
            },
            memory,
            retain_project,
            attempt: Uuid::now_v7(),
            waiting: true,
            activate_on_finish: true,
            error: String::new(),
            selected: previous.and_then(|row| row.selected),
        };
        if let Some(sound) = record.sound {
            let Some(membership) = echo_catalog::sound_membership(tx, &sound.to_string())? else {
                return Err(invalid("library sound is unavailable"));
            };
            echo_catalog::set_sound_membership(
                tx,
                &sound.to_string(),
                membership.in_memory || memory,
                membership.in_materials || !memory,
                &membership.material_category,
            )?;
        }
        save_wave_listening_project(tx, &record)?;
        echo_catalog::bind_wave_listening_project(tx, &record)?;
        encode(&record)
    })
}

pub(super) fn finish_wave_listening(
    catalog: &str,
    id: &str,
    attempt: &str,
    snapshot: &str,
    audio: &str,
) -> Result<(), String> {
    let id = mapped(id.parse())?;
    let attempt = mapped(attempt.parse::<Uuid>())?;
    let record = read_library(catalog, |tx| wave_listening_project(tx, id))?;
    if !record.waiting || record.attempt != attempt {
        return Err("this Wave render has been superseded".into());
    }
    let audio = Path::new(audio);
    let audio_hash = mapped(echo_core::hash_file(audio))?;
    let project_hash = mapped(echo_core::hash_file(Path::new(snapshot)))?;
    let wave_return = (!record.sources.is_empty()).then_some(WaveReturnEvidence {
        output_hash: audio_hash,
        sources: record.sources,
    });
    let request = MaterialImportPayload {
        path: audio.to_owned(),
        assembly_id: String::new(),
        collect_as_memory: record.sound.is_none() && record.memory,
        collect_globally: record.sound.is_none() && !record.memory,
        preserve_existing_source: true,
        wave_return,
        wave_listening: Some(WaveListeningCompletion {
            project: id,
            attempt,
            project_hash,
            audio_hash,
        }),
        category: String::new(),
    };
    mapped(echo_core::import_material(&library(catalog)?, &request))
}

pub(super) fn fail_wave_listening(
    catalog: &str,
    id: &str,
    attempt: &str,
    message: &str,
) -> Result<(), String> {
    let id = mapped(id.parse())?;
    let attempt = mapped(attempt.parse::<Uuid>())?;
    mutate(catalog, |tx| {
        let mut record = wave_listening_project(tx, id)?;
        if record.waiting && record.attempt == attempt {
            record.waiting = false;
            record.error = message.chars().take(1024).collect();
            save_wave_listening_project(tx, &record)?;
        }
        Ok(())
    })
}

pub(super) fn list_wave_listening(catalog: &str) -> Result<String, String> {
    read_library(catalog, |tx| encode(&wave_listening_projects(tx)?))
}

pub(super) fn wave_listening_history(
    catalog: &str,
    id: &str,
    offset: u32,
) -> Result<String, String> {
    let id = mapped(id.parse())?;
    read_library(catalog, |tx| {
        encode(&echo_catalog::wave_listening_editions(tx, id, offset)?)
    })
}

pub(super) fn select_wave_listening(catalog: &str, id: &str, edition: &str) -> Result<(), String> {
    let id = mapped(id.parse())?;
    let edition = mapped(edition.parse())?;
    mutate(catalog, |tx| {
        echo_catalog::select_wave_listening_edition(tx, id, edition)
    })
}
