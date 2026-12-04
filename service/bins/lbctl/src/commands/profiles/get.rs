//! `lbctl profiles get` → `profiles.get`.

use clap::Args;
use serde_json::{Value, json};

/// Show a profile.
#[derive(Debug, Args)]
pub(crate) struct GetArgs {
    /// Profile id or name.
    pub(crate) profile: String,
}

impl GetArgs {
    /// The API request.
    pub(crate) fn request(&self) -> (&'static str, Value) {
        ("profiles.get", json!({"profile": self.profile}))
    }
}
