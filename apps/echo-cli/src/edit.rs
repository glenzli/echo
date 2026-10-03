//! Real CLI consumer of the saved-state editor facade.

use std::path::PathBuf;

use clap::Subcommand;
use echo_desktop_bridge::editor_commands::{self, InspectRequest};

#[derive(Debug, Subcommand)]
pub(crate) enum EditCommand {
    /// Reports the versioned contract and currently supported editor operations.
    Capabilities,
    /// Emits saved identities and timing from one existing independent session.
    Inspect {
        /// Explicit session directory containing catalog.sqlite; never created or migrated.
        #[arg(long)]
        session: PathBuf,
        /// Add saved controls, source-file metadata and conservative session-lock observations.
        #[arg(long)]
        diagnostics: bool,
    },
}

pub(crate) fn run(command: EditCommand) -> anyhow::Result<()> {
    match command {
        EditCommand::Capabilities => {
            println!("{}", editor_commands::capabilities().to_json());
            Ok(())
        }
        EditCommand::Inspect {
            session,
            diagnostics,
        } => {
            let request = InspectRequest {
                session_root: session,
            };
            let response = if diagnostics {
                editor_commands::inspect_with_diagnostics(&request)
            } else {
                editor_commands::inspect(&request)
            };
            match response {
                Ok(response) => {
                    println!("{}", response.to_json());
                    Ok(())
                }
                Err(error) => {
                    println!("{}", error.to_json());
                    Err(error.into())
                }
            }
        }
    }
}
