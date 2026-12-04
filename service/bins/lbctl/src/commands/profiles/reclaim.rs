//! `lbctl profiles reclaim` → `profiles.reclaim`.

use clap::Args;
use serde_json::{Value, json};

/// Take back a profile handed over to another user.
#[derive(Debug, Args)]
pub(crate) struct ReclaimArgs {
    /// Profile id or name.
    pub(crate) profile: String,
    /// Act on a profile of another client.
    #[arg(long)]
    pub(crate) force: bool,
}

impl ReclaimArgs {
    /// The API request.
    pub(crate) fn request(&self) -> (&'static str, Value) {
        (
            "profiles.reclaim",
            json!({"profile": self.profile, "force": self.force}),
        )
    }
}
