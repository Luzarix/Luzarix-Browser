//! `lbctl engines remove` → `engines.remove`.

use clap::Args;
use serde_json::{Value, json};

/// Remove an installed engine.
#[derive(Debug, Args)]
pub(crate) struct RemoveArgs {
    /// The version.
    pub(crate) version: String,
    /// The development build of that version, not the release.
    #[arg(long)]
    pub(crate) dev: bool,
}

impl RemoveArgs {
    /// The API request.
    pub(crate) fn request(&self) -> (&'static str, Value) {
        let channel = if self.dev { "dev" } else { "release" };
        (
            "engines.remove",
            json!({"version": self.version, "channel": channel}),
        )
    }
}
