//! Resolve previously prepared projects within the originating library.
use std::path::Path;

use echo_catalog::{CatalogError, CatalogErrorKind, WaveEditingCopy};
use serde::Serialize;

use super::{encode, mapped, read_library};

pub(super) fn recent_editing_copies(catalog: &str, offset: u32) -> Result<String, String> {
    #[derive(Serialize)]
    struct CopySummary {
        id: uuid::Uuid,
        label: String,
        created_at_millis: i64,
        source_count: usize,
    }
    read_library(catalog, |tx| {
        let rows = echo_catalog::recent_wave_editing_copies(tx, offset)?
            .into_iter()
            .map(|copy| CopySummary {
                id: copy.id,
                label: copy.label,
                created_at_millis: copy.created_at_millis,
                source_count: copy.sources.len(),
            })
            .collect::<Vec<_>>();
        encode(&rows)
    })
}

pub(super) fn editing_copy_project(catalog: &str, copy_id: &str) -> Result<String, String> {
    let copy = find_copy(catalog, copy_id)?;
    let root = mapped(
        Path::new(catalog)
            .parent()
            .ok_or("library has no storage directory")?
            .canonicalize(),
    )?;
    let path = root.join(copy.project_path);
    if mapped(path.canonicalize())? != path || !path.is_file() {
        return Err("the prepared Wave project is unavailable".into());
    }
    crate::editor_project::verify_saved_project(&path)?;
    Ok(path.to_string_lossy().into_owned())
}

pub(super) fn find_copy(catalog: &str, copy_id: &str) -> Result<WaveEditingCopy, String> {
    let id = mapped(copy_id.parse())?;
    read_library(catalog, |tx| {
        echo_catalog::wave_editing_copy(tx, id)?.ok_or_else(|| {
            CatalogError::new(
                CatalogErrorKind::Other,
                "the selected Wave editing copy is unavailable",
            )
        })
    })
}
