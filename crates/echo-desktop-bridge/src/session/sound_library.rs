//! Collection browsing, intake and durable media destinations for the desktop.

use super::{LibrarySession, SessionError, now_millis};
use echo_catalog::{
    AudioSpacePath, CatalogError, CatalogErrorKind, JobKind, MaterialImportPayload,
    SoundMembership, WaveListeningProject,
};
use rusqlite::Transaction;
use std::{
    collections::{HashMap, HashSet},
    path::Path,
};

pub(super) struct WaveBrowseProjects(HashMap<String, WaveListeningProject>);

impl WaveBrowseProjects {
    pub(super) fn read(
        transaction: &Transaction<'_>,
        enable_wave: bool,
        scope_ids: Option<&HashSet<String>>,
    ) -> Result<Self, CatalogError> {
        if !enable_wave || scope_ids.is_some_and(HashSet::is_empty) {
            return Ok(Self(HashMap::new()));
        }
        Ok(Self(
            echo_catalog::active_wave_listening_projects(transaction)?
                .into_iter()
                .filter_map(|project| {
                    let id = project.sound?.to_string();
                    scope_ids
                        .is_none_or(|ids| ids.contains(&id))
                        .then_some((id, project))
                })
                .collect(),
        ))
    }

    pub(super) fn selected_asset_ids(&self) -> HashSet<String> {
        self.0
            .values()
            .filter_map(|project| Some(project.selected.as_ref()?.asset.to_string()))
            .collect()
    }

    pub(super) fn project(&self, sound_id: &str) -> Option<&WaveListeningProject> {
        self.0.get(sound_id)
    }

    pub(super) fn preview<'a, T>(
        project: Option<&WaveListeningProject>,
        previews: &'a HashMap<String, T>,
    ) -> Option<&'a T> {
        previews.get(&project?.selected.as_ref()?.asset.to_string())
    }

    pub(super) fn path_previews<'a>(
        &self,
        paths: &'a [AudioSpacePath],
    ) -> HashMap<String, &'a AudioSpacePath> {
        let selected = self.selected_asset_ids();
        if selected.is_empty() {
            return HashMap::new();
        }
        paths
            .iter()
            .filter(|entry| selected.contains(&entry.id))
            .map(|entry| (entry.id.clone(), entry))
            .collect()
    }

    fn effective_path<'a>(
        &self,
        row: &'a AudioSpacePath,
        previews: &HashMap<String, &'a AudioSpacePath>,
    ) -> &'a AudioSpacePath {
        Self::preview(self.project(&row.id), previews)
            .copied()
            .unwrap_or(row)
    }
}

pub(super) fn source_collection_ids(
    transaction: &Transaction<'_>,
    collection: &str,
    asset_ids: &[String],
) -> Result<HashSet<String>, CatalogError> {
    let mut ids: HashSet<_> = asset_ids.iter().cloned().collect();
    let includes: fn(&SoundMembership) -> bool = match collection {
        "project" | "explicit" => return Ok(ids),
        "memories" => |membership| membership.in_memory,
        "materials" => |membership| membership.in_materials,
        _ => {
            return Err(CatalogError::new(
                CatalogErrorKind::Constraint,
                "unknown source collection",
            ));
        }
    };
    ids.extend(
        echo_catalog::sound_memberships(transaction)?
            .into_iter()
            .filter_map(|(id, membership)| includes(&membership).then_some(id)),
    );
    Ok(ids)
}

impl LibrarySession {
    pub(crate) fn missing_recording_paths(&self) -> Result<Vec<String>, SessionError> {
        self.catalog
            .with_transaction(|tx| -> Result<_, CatalogError> {
                let projects = WaveBrowseProjects::read(tx, !self.independent, None)?;
                let paths = echo_catalog::list_audio_space_paths(tx)?;
                let previews = projects.path_previews(&paths);
                Ok(paths
                    .iter()
                    .map(|row| projects.effective_path(row, &previews))
                    .filter(|row| row.path_status == "missing")
                    .map(|row| row.path.to_string_lossy().into_owned())
                    .collect())
            })
            .map_err(SessionError::from)
    }

    pub(crate) fn revisit_navigation(
        &self,
        now: i64,
        include_scope: bool,
    ) -> Result<crate::ffi::RevisitNavigationWire, SessionError> {
        self.catalog
            .with_transaction(|tx| -> Result<_, CatalogError> {
                let counts = echo_catalog::revisit_navigation(tx, now)?;
                let projects = WaveBrowseProjects::read(tx, !self.independent, None)?;
                let paths = echo_catalog::list_audio_space_paths(tx)?;
                let previews = projects.path_previews(&paths);
                let mut memory_ids = Vec::new();
                let mut missing = 0;
                for row in paths.iter().filter(|row| row.in_memory) {
                    if projects.effective_path(row, &previews).path_status == "missing" {
                        missing += 1;
                    }
                    if include_scope {
                        memory_ids.push(row.id.clone());
                    }
                }
                Ok(crate::ffi::RevisitNavigationWire {
                    first_asset_id: counts.first_asset_id.unwrap_or_default(),
                    all: counts.all,
                    recent: counts.recent,
                    listened: counts.listened,
                    liked: counts.liked,
                    five_star: counts.five_star,
                    with_speech: counts.with_speech,
                    missing,
                    memory_ids,
                })
            })
            .map_err(SessionError::from)
    }

    pub(crate) fn set_sound_membership(
        &self,
        id: &str,
        memory: bool,
        materials: bool,
        category: &str,
    ) -> Result<(), SessionError> {
        self.catalog
            .with_transaction(|tx| {
                echo_catalog::set_sound_membership(tx, id, memory, materials, category)
            })
            .map_err(SessionError::from)
    }

    pub(crate) fn project_materials(&self, assembly_id: &str) -> Result<Vec<String>, SessionError> {
        self.catalog
            .with_transaction(|tx| echo_catalog::project_material_ids(tx, assembly_id))
            .map_err(SessionError::from)
    }

    pub(crate) fn queue_material_import(
        &self,
        path: &str,
        assembly_id: &str,
        global: bool,
        category: &str,
    ) -> Result<(), SessionError> {
        if self.independent {
            return Err(error(
                "Use explicit project source admission in independent editing",
            ));
        }
        let request = MaterialImportPayload {
            path: Path::new(path).to_owned(),
            assembly_id: assembly_id.to_owned(),
            collect_globally: global,
            collect_as_memory: false,
            preserve_existing_source: false,
            wave_return: None,
            wave_listening: None,
            category: category.to_owned(),
        };
        request.validate()?;
        if !request.path.is_file() {
            return Err(error("material file is unavailable"));
        }
        let payload = serde_json::to_value(&request).map_err(|e| error(&e.to_string()))?;
        self.catalog
            .with_transaction(|tx| {
                if !assembly_id.is_empty() {
                    let id = assembly_id.parse().map_err(|_| {
                        echo_catalog::CatalogError::new(
                            echo_catalog::CatalogErrorKind::Other,
                            "invalid project",
                        )
                    })?;
                    if echo_catalog::latest_sound_assembly(tx, id)?.is_none() {
                        return Err(echo_catalog::CatalogError::new(
                            echo_catalog::CatalogErrorKind::Other,
                            "project does not exist",
                        ));
                    }
                }
                echo_catalog::enqueue_job(
                    tx,
                    &format!("material-{}", uuid::Uuid::now_v7()),
                    JobKind::ImportMaterial,
                    &payload,
                    now_millis(),
                )
            })
            .map_err(SessionError::from)
    }

    pub(crate) fn memory_output_path(&self, assembly_id: &str) -> Result<String, SessionError> {
        let id: echo_domain::SoundAssemblyId =
            assembly_id.parse().map_err(|_| error("invalid project"))?;
        if self
            .catalog
            .with_transaction(|tx| echo_catalog::latest_sound_assembly(tx, id))?
            .is_none()
        {
            return Err(error("project does not exist"));
        }
        let root = self
            .catalog_path
            .parent()
            .ok_or_else(|| error("catalog has no media directory"))?
            .join("media/memories")
            .join(id.to_string());
        std::fs::create_dir_all(&root)
            .map_err(|e| error(&format!("cannot create memory directory: {e}")))?;
        Ok(root
            .join(format!("{}.wav", uuid::Uuid::now_v7()))
            .to_string_lossy()
            .into_owned())
    }

    pub(crate) fn preserve_assembly_memory(
        &self,
        assembly_id: &str,
        export_id: i64,
    ) -> Result<(), SessionError> {
        // Native rendering has already atomically published and hashed this export.
        // Only managed editions are accepted as collection dependencies.
        let root = self
            .catalog_path
            .parent()
            .ok_or_else(|| error("catalog has no media directory"))?
            .join("media/memories");
        let root = root.canonicalize().map_err(|e| error(&e.to_string()))?;
        self.catalog
            .with_transaction(|tx| -> Result<(), SessionError> {
                let path: String = tx
                    .query_row(
                        "SELECT output_path FROM sound_assembly_exports WHERE id = ?1",
                        [export_id],
                        |r| r.get(0),
                    )
                    .map_err(|e| error(&e.to_string()))?;
                let path = Path::new(&path)
                    .canonicalize()
                    .map_err(|e| error(&e.to_string()))?;
                if !path.starts_with(&root) {
                    return Err(error(
                        "memory edition must be stored in the managed media directory",
                    ));
                }
                echo_catalog::preserve_assembly_memory(tx, assembly_id, export_id, now_millis())?;
                Ok(())
            })
    }
}

fn error(message: &str) -> SessionError {
    SessionError {
        message: message.to_owned(),
    }
}

#[cfg(test)]
mod tests;
