//! `lbctl profiles kill` → `profiles.kill`.

use clap::Args;
use serde_json::{Value, json};

/// End a profile's engine at once.
#[derive(Debug, Args)]
pub(crate) struct KillArgs {
    /// Profile id or name.
    pub(crate) profile: String,
    /// Act on a profile of another client.
    #[arg(long)]
    pub(crate) force: bool,
}

impl KillArgs {
    /// The API request.
    pub(crate) fn request(&self) -> (&'static str, Value) {
        (
            "profiles.kill",
            json!({"profile": self.profile, "force": self.force}),
        )
    }
}
