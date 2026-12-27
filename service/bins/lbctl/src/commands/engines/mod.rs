//! `lbctl engines ...`: one file per command.

mod cancel_install;
mod check_updates;
mod install;
mod list;
mod remove;

use clap::Subcommand;
use serde_json::Value;

/// Engine commands.
#[derive(Debug, Subcommand)]
pub(crate) enum EngineCommand {
    /// Installed engines, newest first.
    List(list::ListArgs),
    /// Install a release (the newest by default) or a local development build.
    Install(install::InstallArgs),
    /// End the download of the engine that is being installed.
    CancelInstall(cancel_install::CancelInstallArgs),
    /// Remove an installed engine.
    Remove(remove::RemoveArgs),
    /// Ask the release channel for a newer engine.
    CheckUpdates(check_updates::CheckUpdatesArgs),
}

impl EngineCommand {
    /// The API method and params.
    pub(crate) fn request(&self) -> (&'static str, Value) {
        match self {
            EngineCommand::List(args) => args.request(),
            EngineCommand::Install(args) => args.request(),
            EngineCommand::CancelInstall(args) => args.request(),
            EngineCommand::Remove(args) => args.request(),
            EngineCommand::CheckUpdates(args) => args.request(),
        }
    }
}
