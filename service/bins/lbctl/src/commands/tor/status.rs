//! `lbctl tor status` → `tor.status`.

use clap::Args;
use serde_json::{Value, json};

/// Show how the program is connected to the Tor network.
#[derive(Debug, Args)]
pub(crate) struct StatusArgs {}

impl StatusArgs {
    /// The API request.
    pub(crate) fn request(&self) -> (&'static str, Value) {
        ("tor.status", json!({}))
    }
}
