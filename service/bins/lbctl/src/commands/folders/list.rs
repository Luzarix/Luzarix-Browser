//! `lbctl folders list` → `folders.list`.

use clap::Args;
use serde_json::{Value, json};

/// Every folder, the empty ones too.
#[derive(Debug, Args)]
pub(crate) struct ListArgs {}

impl ListArgs {
    /// The API request.
    pub(crate) fn request(&self) -> (&'static str, Value) {
        ("folders.list", json!({}))
    }
}
