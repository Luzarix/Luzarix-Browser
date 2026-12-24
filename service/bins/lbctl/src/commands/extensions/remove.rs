//! `lbctl extensions remove` → `extensions.remove`.

use clap::Args;
use serde_json::{Value, json};

/// Remove an extension and its data.
#[derive(Debug, Args)]
pub(crate) struct RemoveArgs {
    /// Profile id or name.
    pub(crate) profile: String,
    /// Extension id.
    pub(crate) extension: String,
    /// Act on a profile created by another client.
    #[arg(long)]
    pub(crate) force: bool,
}

impl RemoveArgs {
    /// The API request.
    pub(crate) fn request(&self) -> (&'static str, Value) {
        let params = json!({
            "profile": self.profile,
            "extension": self.extension,
            "force": self.force,
        });
        ("extensions.remove", params)
    }
}
