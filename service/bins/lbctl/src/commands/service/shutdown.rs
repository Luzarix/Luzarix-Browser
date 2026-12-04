//! `lbctl service shutdown` → `service.shutdown`.

use clap::Args;
use serde_json::{Value, json};

/// Stop the service.
#[derive(Debug, Args)]
pub(crate) struct ShutdownArgs {
    /// Stop running profiles first.
    #[arg(long)]
    pub(crate) stop_profiles: bool,
}

impl ShutdownArgs {
    /// The API request.
    pub(crate) fn request(&self) -> (&'static str, Value) {
        (
            "service.shutdown",
            json!({"stop_profiles": self.stop_profiles}),
        )
    }
}
