//! `lbctl engines list` → `engines.list`.

use clap::Args;
use serde_json::{Value, json};

/// Installed engines, newest first.
#[derive(Debug, Args)]
pub(crate) struct ListArgs {}

impl ListArgs {
    /// The API request.
    pub(crate) fn request(&self) -> (&'static str, Value) {
        ("engines.list", json!({}))
    }
}
