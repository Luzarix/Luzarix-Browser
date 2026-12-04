//! `lbctl proxies ...`: one file per command.

mod add;
mod check;
mod delete;
mod import;
mod list;
mod rotate;

use clap::Subcommand;
use serde_json::Value;

/// Proxy commands.
#[derive(Debug, Subcommand)]
pub(crate) enum ProxyCommand {
    /// Add a proxy.
    Add(add::AddArgs),
    /// List proxies.
    List(list::ListArgs),
    /// Delete a proxy.
    Delete(delete::DeleteArgs),
    /// Check a proxy.
    Check(check::CheckArgs),
    /// Import proxies from a file.
    Import(import::ImportArgs),
    /// Change a mobile proxy's IP with its rotation link.
    Rotate(rotate::RotateArgs),
}

impl ProxyCommand {
    /// The API method and params.
    pub(crate) fn request(&self) -> (&'static str, Value) {
        match self {
            ProxyCommand::Add(args) => args.request(),
            ProxyCommand::List(args) => args.request(),
            ProxyCommand::Delete(args) => args.request(),
            ProxyCommand::Check(args) => args.request(),
            ProxyCommand::Import(args) => args.request(),
            ProxyCommand::Rotate(args) => args.request(),
        }
    }
}
