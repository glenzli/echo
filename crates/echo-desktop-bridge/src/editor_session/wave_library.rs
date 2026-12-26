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
        ) -> Result<String>;
        fn wave_collection_status(catalog: &str, ids: &str) -> Result<String>;
        fn related_wave_sounds(catalog: &str, sound: &str, offset: u32) -> Result<String>;
        fn remove_wave_return(catalog: &str, result: &str, source: &str) -> Result<()>;
    }
}
use crate::editor_session::wave_handoff::export_wave_project;
mod collection;
use collection::{
    queue_wave_collection, related_wave_sounds, remove_wave_return, wave_collection_status,
};
