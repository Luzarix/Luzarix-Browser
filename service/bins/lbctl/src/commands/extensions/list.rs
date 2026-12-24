//! `lbctl extensions list` → `extensions.list`.

use clap::Args;
use serde_json::{Value, json};

/// List the installed extensions.
#[derive(Debug, Args)]
pub(crate) struct ListArgs {
    /// Profile id or name.
    pub(crate) profile: String,
}

impl ListArgs {
    /// The API request.
    pub(crate) fn request(&self) -> (&'static str, Value) {
        ("extensions.list", json!({"profile": self.profile}))
    }
}
