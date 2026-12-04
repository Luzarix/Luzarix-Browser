//! `lbctl profiles stop` → `profiles.stop`.

use clap::Args;
use serde_json::{Value, json};

/// Stop a profile (data flushed, then the engine exits).
#[derive(Debug, Args)]
pub(crate) struct StopArgs {
    /// Profile id or name.
    pub(crate) profile: String,
    /// Act on a profile of another client.
    #[arg(long)]
    pub(crate) force: bool,
}

impl StopArgs {
    /// The API request.
    pub(crate) fn request(&self) -> (&'static str, Value) {
        (
            "profiles.stop",
            json!({"profile": self.profile, "force": self.force}),
        )
    }
}
