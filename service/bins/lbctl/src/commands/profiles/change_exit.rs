//! `lbctl profiles change-exit` → `profiles.change_exit`.

use clap::Args;
use serde_json::{Value, json};

/// Give a running profile that goes through Tor another address in the same country; what is open ends.
#[derive(Debug, Args)]
pub(crate) struct ChangeExitArgs {
    /// Profile id or name.
    pub(crate) profile: String,
}

impl ChangeExitArgs {
    /// The API request.
    pub(crate) fn request(&self) -> (&'static str, Value) {
        ("profiles.change_exit", json!({"profile": self.profile}))
    }
}
