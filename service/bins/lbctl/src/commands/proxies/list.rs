//! `lbctl proxies list` → `proxies.list`.

use clap::Args;
use serde_json::{Value, json};

/// List proxies.
#[derive(Debug, Args)]
pub(crate) struct ListArgs {}

impl ListArgs {
    /// The API request.
    pub(crate) fn request(&self) -> (&'static str, Value) {
        ("proxies.list", json!({}))
    }
}
