//! File-only Library exchange for Wave. The existing private editor and
//! material intake owners do the actual work.
#[cxx::bridge(namespace = "echo::wave_library")]
mod ffi {
    extern "Rust" {
        fn export_wave_project(
            catalog: &str,
            cache: &str,
            directory: &str,
            request: &str,
        ) -> Result<String>;
        fn queue_wave_collection(
            catalog: &str,
            path: &str,
            memory: bool,
            sources: &str,
            editing_copy: &str,
        ) -> Result<String>;
        fn recent_editing_copies(catalog: &str, offset: u32) -> Result<String>;
        fn editing_copy_project(catalog: &str, copy_id: &str) -> Result<String>;
        fn wave_collection_status(catalog: &str, ids: &str) -> Result<String>;
        fn related_wave_sounds(catalog: &str, sound: &str, offset: u32) -> Result<String>;
        fn remove_wave_return(catalog: &str, result: &str, source: &str) -> Result<()>;
    }
}
use crate::editor_session::wave_handoff::export_wave_project;
use echo_catalog::{CatalogError, CatalogErrorKind};
use rusqlite::{Connection, OpenFlags, Transaction};
use serde::Serialize;
mod collection;
mod history;
use collection::{
    queue_wave_collection, related_wave_sounds, remove_wave_return, wave_collection_status,
};
use history::{editing_copy_project, recent_editing_copies};

fn read_library<T>(
    catalog: &str,
    read: impl FnOnce(&Transaction<'_>) -> Result<T, CatalogError>,
) -> Result<T, String> {
    let mut db = mapped(Connection::open_with_flags(
        catalog,
        OpenFlags::SQLITE_OPEN_READ_ONLY,
    ))?;
    let tx = mapped(db.transaction())?;
    mapped(require_library(&tx))?;
    mapped(read(&tx))
}

pub(super) fn require_library(tx: &Transaction<'_>) -> Result<(), CatalogError> {
    let private: bool = tx.query_row(
        "SELECT EXISTS(SELECT 1 FROM catalog_meta WHERE key='session_kind' AND value='independent-editor-v1')",
        [], |row| row.get(0),
    )?;
    if private {
        return Err(CatalogError::new(
            CatalogErrorKind::Other,
            "collection requires an Echo library",
        ));
    }
    Ok(())
}

fn encode(value: &impl Serialize) -> Result<String, CatalogError> {
    serde_json::to_string(value)
        .map_err(|error| CatalogError::new(CatalogErrorKind::Other, error.to_string()))
}

fn mapped<T, E: std::fmt::Display>(value: Result<T, E>) -> Result<T, String> {
    value.map_err(|error| error.to_string())
}
