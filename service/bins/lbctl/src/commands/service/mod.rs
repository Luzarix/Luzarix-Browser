//! `lbctl service ...`: one file per command.

mod info;
mod shutdown;

use clap::Subcommand;
use serde_json::Value;

/// Service commands.
#[derive(Debug, Subcommand)]
pub(crate) enum ServiceCommand {
    /// Version, data folder, counts, connected clients.
    Info(info::InfoArgs),
    /// Stop the service.
    Shutdown(shutdown::ShutdownArgs),
}

impl ServiceCommand {
    /// The API method and params.
    pub(crate) fn request(&self) -> (&'static str, Value) {
        match self {
            ServiceCommand::Info(args) => args.request(),
            ServiceCommand::Shutdown(args) => args.request(),
        }
    }
}
