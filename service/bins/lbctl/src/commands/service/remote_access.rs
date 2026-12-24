//! `lbctl service remote-access` → `service.remote_access.status`, `lbctl service token` →
//! `service.remote_access.token` / `replace_token`.

use clap::Args;
use serde_json::{Value, json};

/// Whether the service listens to the network.
#[derive(Debug, Args)]
pub(crate) struct RemoteAccessArgs {}

impl RemoteAccessArgs {
    /// The API request.
    pub(crate) fn request(&self) -> (&'static str, Value) {
        ("service.remote_access.status", json!({}))
    }
}

/// The token of network clients.
#[derive(Debug, Args)]
pub(crate) struct TokenArgs {
    /// Make another token; clients connected with the old one are disconnected.
    #[arg(long)]
    pub(crate) replace: bool,
}

impl TokenArgs {
    /// The API request.
    pub(crate) fn request(&self) -> (&'static str, Value) {
        let method = match self.replace {
            true => "service.remote_access.replace_token",
            false => "service.remote_access.token",
        };
        (method, json!({}))
    }
}
