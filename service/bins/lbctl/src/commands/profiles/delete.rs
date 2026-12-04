//! `lbctl profiles delete` → `profiles.delete`.

use clap::Args;
use serde_json::{Value, json};

/// Delete a profile and its data.
#[derive(Debug, Args)]
pub(crate) struct DeleteArgs {
    /// Profile id or name.
    pub(crate) profile: String,
    /// Act on a profile of another client.
    #[arg(long)]
    pub(crate) force: bool,
}

impl DeleteArgs {
    /// The API request.
    pub(crate) fn request(&self) -> (&'static str, Value) {
        (
            "profiles.delete",
            json!({"profile": self.profile, "force": self.force}),
        )
    }
}
