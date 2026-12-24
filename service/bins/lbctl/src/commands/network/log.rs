//! `lbctl network log` → `network.log.subscribe`, then its `network.request` events.

use clap::Args;
use serde_json::{Value, json};

use crate::commands::without_nulls;

/// Print the finished requests of the profile's pages and workers until Ctrl+C.
#[derive(Debug, Args)]
pub(crate) struct LogArgs {
    /// Profile id or name.
    pub(crate) profile: String,
    /// Only addresses containing this text.
    #[arg(long)]
    pub(crate) contains: Option<String>,
}

impl LogArgs {
    /// The API request.
    pub(crate) fn request(&self) -> (&'static str, Value) {
        let params = json!({
            "profile": self.profile,
            "enabled": true,
            "url_contains": self.contains,
        });
        ("network.log.subscribe", without_nulls(params))
    }
}
