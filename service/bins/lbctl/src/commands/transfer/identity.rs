//! `lbctl transfer identity` → `transfer.identity`.

use clap::Args;
use serde_json::{Value, json};

/// This manager's recipient code.
#[derive(Debug, Args)]
pub(crate) struct IdentityArgs {}

impl IdentityArgs {
    /// The API request.
    pub(crate) fn request(&self) -> (&'static str, Value) {
        ("transfer.identity", json!({}))
    }
}
