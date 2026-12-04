//! `lbctl engines check-updates` → `engines.check_updates`.

use clap::Args;
use serde_json::{Value, json};

/// Ask the release channel for a newer engine.
#[derive(Debug, Args)]
pub(crate) struct CheckUpdatesArgs {}

impl CheckUpdatesArgs {
    /// The API request.
    pub(crate) fn request(&self) -> (&'static str, Value) {
        ("engines.check_updates", json!({}))
    }
}
