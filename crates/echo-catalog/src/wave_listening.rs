//! Echo's durable selection of audio editions returned by Wave. The listening
//! state belongs to the library and never enters a portable Wave package.

use std::path::PathBuf;

use echo_domain::{AssetId, ContentHash};
use rusqlite::{OptionalExtension, Transaction};
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use uuid::Uuid;

use crate::{CatalogError, CatalogErrorKind, WaveReturnSource};

const PROJECTS: &str = "echo.wave-listening/1/project/";
const EDITIONS: &str = "echo.wave-listening/1/edition/";
const SOUNDS: &str = "echo.wave-listening/1/sound/";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WaveListeningProject {
    pub id: Uuid,
    pub sound: Option<AssetId>,
    pub path: PathBuf,
    pub label: String,
    pub sources: Vec<WaveReturnSource>,
    pub memory: bool,
    pub retain_project: bool,
    pub attempt: Uuid,
    pub waiting: bool,
    pub activate_on_finish: bool,
    pub error: String,
    pub selected: Option<WaveListeningEdition>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WaveListeningEdition {
    pub id: Uuid,
    pub asset: AssetId,
    pub project_hash: ContentHash,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub project_path: Option<PathBuf>,
    pub retain_project: bool,
    pub created_at_millis: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WaveListeningCompletion {
    pub project: Uuid,
    pub attempt: Uuid,
    pub project_hash: ContentHash,
    pub audio_hash: ContentHash,
}

fn invalid(message: impl Into<String>) -> CatalogError {
    CatalogError::new(CatalogErrorKind::Constraint, message)
}

fn decode<T: DeserializeOwned>(value: &str) -> Result<T, CatalogError> {
    serde_json::from_str(value).map_err(|error| invalid(error.to_string()))
}

fn put(tx: &Transaction<'_>, key: &str, value: &impl Serialize) -> Result<(), CatalogError> {
    let data = serde_json::to_string(value).map_err(|error| invalid(error.to_string()))?;
    tx.execute(
        "INSERT INTO catalog_meta(key,value) VALUES (?1,?2) ON CONFLICT(key) DO UPDATE SET value=excluded.value",
        (key, data),
    )?;
    Ok(())
}

fn get<T: DeserializeOwned>(tx: &Transaction<'_>, key: &str) -> Result<Option<T>, CatalogError> {
    tx.query_row(
        "SELECT value FROM catalog_meta WHERE key=?1",
        [key],
        |row| row.get::<_, String>(0),
    )
    .optional()?
    .map(|value| decode(&value))
    .transpose()
}

fn list<T: DeserializeOwned>(
    tx: &Transaction<'_>,
    prefix: &str,
    offset: u32,
    limit: i64,
) -> Result<Vec<T>, CatalogError> {
    let mut statement = tx.prepare_cached(
        "SELECT value FROM catalog_meta WHERE key GLOB ?1 ORDER BY key DESC LIMIT ?2 OFFSET ?3",
    )?;
    statement
        .query_map((format!("{prefix}*"), limit, offset), |row| {
            row.get::<_, String>(0)
        })?
        .map(|row| decode(&row?))
        .collect()
}

/// Projects with saved, pending or failed listening attempts.
pub fn wave_listening_projects(
    tx: &Transaction<'_>,
) -> Result<Vec<WaveListeningProject>, CatalogError> {
    list(tx, PROJECTS, 0, -1)
}

/// A bounded newest-first page of rendered editions.
pub fn wave_listening_editions(
    tx: &Transaction<'_>,
    id: Uuid,
    offset: u32,
) -> Result<Vec<WaveListeningEdition>, CatalogError> {
    list(tx, &format!("{EDITIONS}{id}/"), offset, 32)
}

pub fn wave_listening_project(
    tx: &Transaction<'_>,
    id: Uuid,
) -> Result<WaveListeningProject, CatalogError> {
    get(tx, &format!("{PROJECTS}{id}"))?
        .ok_or_else(|| invalid("Wave listening project is unavailable"))
}

/// One active listening project per library sound. History may contain other
/// projects which rendered to the same content-addressed recording.
pub fn active_wave_listening_projects(
    tx: &Transaction<'_>,
) -> Result<Vec<WaveListeningProject>, CatalogError> {
    let ids: Vec<Uuid> = list(tx, SOUNDS, 0, -1)?;
    ids.into_iter()
        .map(|id| wave_listening_project(tx, id))
        .collect()
}

pub fn bind_wave_listening_project(
    tx: &Transaction<'_>,
    project: &WaveListeningProject,
) -> Result<(), CatalogError> {
    if let Some(sound) = project.sound {
        put(tx, &format!("{SOUNDS}{sound}"), &project.id)?;
    }
    Ok(())
}

pub fn save_wave_listening_project(
    tx: &Transaction<'_>,
    project: &WaveListeningProject,
) -> Result<(), CatalogError> {
    put(tx, &format!("{PROJECTS}{}", project.id), project)
}

/// Accepts the exact requested render at material intake's commit point.
/// Rendering an obsolete attempt leaves the current library state intact.
pub fn complete_wave_listening(
    tx: &Transaction<'_>,
    completion: &WaveListeningCompletion,
    asset: AssetId,
    now: i64,
) -> Result<(), CatalogError> {
    let mut project = wave_listening_project(tx, completion.project)?;
    if !project.waiting || project.attempt != completion.attempt {
        return Err(invalid("this Wave render has been superseded"));
    }
    let crate::AssetLookup::Found(registered) = crate::find_by_id(tx, asset)? else {
        return Err(invalid("rendered audio is unavailable"));
    };
    if registered.original.content_hash != completion.audio_hash {
        return Err(invalid("rendered audio changed before collection"));
    }
    let edition = WaveListeningEdition {
        id: completion.attempt,
        asset,
        project_hash: completion.project_hash,
        project_path: project.retain_project.then(|| project.path.clone()),
        retain_project: project.retain_project,
        created_at_millis: now,
    };
    let previous = project.selected.as_ref().filter(|previous| {
        previous.asset == edition.asset
            && previous.project_hash == edition.project_hash
            && previous.retain_project == edition.retain_project
    });
    if previous.is_none() {
        put(
            tx,
            &format!("{EDITIONS}{}/{}", project.id, edition.id),
            &edition,
        )?;
        if project.activate_on_finish || project.selected.is_none() {
            project.selected = Some(edition);
        }
    }
    if project.sound.is_none() {
        project.sound = Some(asset);
        bind_wave_listening_project(tx, &project)?;
    }
    project.waiting = false;
    project.error.clear();
    save_wave_listening_project(tx, &project)
}

pub fn select_wave_listening_edition(
    tx: &Transaction<'_>,
    id: Uuid,
    edition: Uuid,
) -> Result<(), CatalogError> {
    let mut project = wave_listening_project(tx, id)?;
    project.selected = Some(
        get(tx, &format!("{EDITIONS}{id}/{edition}"))?
            .ok_or_else(|| invalid("Wave listening edition is unavailable"))?,
    );
    project.activate_on_finish = false;
    save_wave_listening_project(tx, &project)?;
    bind_wave_listening_project(tx, &project)
}

#[cfg(test)]
mod tests;
