//! `lbctl extensions update` → `extensions.update`.

use clap::Args;
use serde_json::{Value, json};

use crate::commands::without_nulls;

/// Switch an extension on or off, pin or unpin its button.
#[derive(Debug, Args)]
pub(crate) struct UpdateArgs {
    /// Profile id or name.
    pub(crate) profile: String,
    /// Extension id.
    pub(crate) extension: String,
    /// On (`true`) or off (`false`).
    #[arg(long, required_unless_present = "pinned")]
    pub(crate) enabled: Option<bool>,
    /// Its button on the toolbar (`true`) or in the extensions menu (`false`).
    #[arg(long)]
    pub(crate) pinned: Option<bool>,
    /// Act on a profile created by another client.
    #[arg(long)]
    pub(crate) force: bool,
}

impl UpdateArgs {
    /// The API request.
    pub(crate) fn request(&self) -> (&'static str, Value) {
        let params = json!({
            "profile": self.profile,
            "extension": self.extension,
            "enabled": self.enabled,
            "pinned": self.pinned,
            "force": self.force,
        });
        ("extensions.update", without_nulls(params))
    }
}
