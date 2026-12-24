//! `lbctl profiles check-leaks` → `profiles.check_leaks`.

use clap::Args;
use serde_json::{Value, json};

/// Look for ways past the route of a running profile (about ten seconds).
#[derive(Debug, Args)]
pub(crate) struct CheckLeaksArgs {
    /// Profile id or name.
    pub(crate) profile: String,
}

impl CheckLeaksArgs {
    /// The API request.
    pub(crate) fn request(&self) -> (&'static str, Value) {
        ("profiles.check_leaks", json!({"profile": self.profile}))
    }
}
