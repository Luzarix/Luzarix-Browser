//! `lbctl permissions set` → `permissions.set`.

use clap::Args;
use serde_json::{Value, json};

use crate::commands::without_nulls;

/// Set a permission of an origin.
#[derive(Debug, Args)]
pub(crate) struct SetArgs {
    /// Profile id or name.
    pub(crate) profile: String,
    /// Origin (`https://example.com`).
    pub(crate) origin: String,
    /// Permission (`geolocation`, `notifications`, `camera`, …).
    pub(crate) name: String,
    /// `granted`, `denied` or `prompt`.
    pub(crate) state: String,
}

impl SetArgs {
    /// The API request.
    pub(crate) fn request(&self) -> (&'static str, Value) {
        let params = json!({
            "profile": self.profile,
            "origin": self.origin,
            "name": self.name,
            "state": self.state,
        });
        ("permissions.set", without_nulls(params))
    }
}
