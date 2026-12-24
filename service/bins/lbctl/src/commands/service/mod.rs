//! `lbctl service ...`: one file per command.

mod info;
mod remote_access;
mod settings;
mod shutdown;

use clap::Subcommand;
use serde_json::Value;

/// Service commands.
#[derive(Debug, Subcommand)]
pub(crate) enum ServiceCommand {
    /// Version, data folder, counts, connected clients.
    Info(info::InfoArgs),
    /// The settings of the service, or new ones.
    Settings(settings::SettingsArgs),
    /// Whether the service listens to the network: address, certificate fingerprint, clients.
    RemoteAccess(remote_access::RemoteAccessArgs),
    /// The token of network clients, or another one.
    Token(remote_access::TokenArgs),
    /// Stop the service.
    Shutdown(shutdown::ShutdownArgs),
}

impl ServiceCommand {
    /// The API method and params.
    pub(crate) fn request(&self) -> (&'static str, Value) {
        match self {
            ServiceCommand::Info(args) => args.request(),
            ServiceCommand::Settings(args) => args.request(),
            ServiceCommand::RemoteAccess(args) => args.request(),
            ServiceCommand::Token(args) => args.request(),
            ServiceCommand::Shutdown(args) => args.request(),
        }
    }
}
