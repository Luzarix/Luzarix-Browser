//! Commands: `commands/<group>/<command>.rs`, each building one API request.

mod engines;
mod profiles;
mod proxies;
mod service;

use clap::Subcommand;
use serde_json::Value;

/// A command group.
#[derive(Debug, Subcommand)]
pub(crate) enum Command {
    /// Engine commands.
    #[command(subcommand)]
    Engines(engines::EngineCommand),
    /// Profile commands.
    #[command(subcommand)]
    Profiles(profiles::ProfileCommand),
    /// Proxy commands.
    #[command(subcommand)]
    Proxies(proxies::ProxyCommand),
    /// Service commands.
    #[command(subcommand)]
    Service(service::ServiceCommand),
}

impl Command {
    /// The API method and params of the command.
    pub(crate) fn request(&self) -> (&'static str, Value) {
        match self {
            Command::Engines(command) => command.request(),
            Command::Profiles(command) => command.request(),
            Command::Proxies(command) => command.request(),
            Command::Service(command) => command.request(),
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
