//! Commands: `commands/<group>/<command>.rs`, each building one API request.

mod engines;
mod fingerprint;
mod profiles;
mod proxies;
mod service;
mod transfer;

use clap::Subcommand;
use serde_json::Value;

/// A command group.
#[derive(Debug, Subcommand)]
pub(crate) enum Command {
    /// Engine commands.
    #[command(subcommand)]
    Engines(engines::EngineCommand),
    /// Device models: generate, validate, catalogue.
    #[command(subcommand)]
    Fingerprint(fingerprint::FingerprintCommand),
    /// Profile commands.
    #[command(subcommand)]
    Profiles(profiles::ProfileCommand),
    /// Proxy commands.
    #[command(subcommand)]
    Proxies(proxies::ProxyCommand),
    /// Service commands.
    #[command(subcommand)]
    Service(service::ServiceCommand),
    /// Profile transfer: recipient code and contacts.
    #[command(subcommand)]
    Transfer(transfer::TransferCommand),
}

impl Command {
    /// The API method and params of the command.
    pub(crate) fn request(&self) -> (&'static str, Value) {
        match self {
            Command::Engines(command) => command.request(),
            Command::Fingerprint(command) => command.request(),
            Command::Profiles(command) => command.request(),
            Command::Proxies(command) => command.request(),
            Command::Service(command) => command.request(),
            Command::Transfer(command) => command.request(),
        }
    }
}

/// Drops `null` members (options not given on the command line), at every depth.
pub(crate) fn without_nulls(mut value: Value) -> Value {
    if let Some(object) = value.as_object_mut() {
        object.retain(|_, member| !member.is_null());
        for member in object.values_mut() {
            *member = without_nulls(member.take());
        }
    }
    value
}

/// An absolute form of a path given on the command line (the service may run in another folder).
pub(crate) fn absolute(path: &str) -> String {
    std::path::absolute(path)
        .map_or_else(|_| path.to_string(), |p| p.to_string_lossy().into_owned())
}
