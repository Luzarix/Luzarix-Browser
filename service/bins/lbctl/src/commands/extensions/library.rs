//! `lbctl extensions library` → `extensions.library.list`.

use clap::Args;
use serde_json::{Value, json};

/// List the packages that were installed from files before.
#[derive(Debug, Args)]
pub(crate) struct LibraryArgs {}

impl LibraryArgs {
    /// The API request.
    pub(crate) fn request(&self) -> (&'static str, Value) {
        ("extensions.library.list", json!({}))
    }
}
