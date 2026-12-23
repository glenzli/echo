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
        fn queue_wave_collection(catalog: &str, path: &str, memory: bool) -> Result<()>;
    }
}
use crate::editor_session::wave_handoff::export_wave_project;

fn queue_wave_collection(catalog: &str, path: &str, memory: bool) -> Result<(), String> {
    crate::editor_session::wave_handoff::queue_wave_collection(catalog, path, memory)
}
