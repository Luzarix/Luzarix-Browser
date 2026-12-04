//! `lbctl proxies ...`: one file per command.

mod add;
mod delete;
mod list;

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
}

impl ProxyCommand {
    /// The API method and params.
    pub(crate) fn request(&self) -> (&'static str, Value) {
        match self {
            ProxyCommand::Add(args) => args.request(),
            ProxyCommand::List(args) => args.request(),
            ProxyCommand::Delete(args) => args.request(),
        }
    }
}
