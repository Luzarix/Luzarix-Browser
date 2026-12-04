//! `lbctl service info` → `service.info`.

use clap::Args;
use serde_json::{Value, json};

/// Version, data folder, counts, connected clients.
#[derive(Debug, Args)]
pub(crate) struct InfoArgs {}

impl InfoArgs {
    /// The API request.
    pub(crate) fn request(&self) -> (&'static str, Value) {
        ("service.info", json!({}))
    }
}
