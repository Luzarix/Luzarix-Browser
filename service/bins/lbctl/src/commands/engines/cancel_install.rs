//! `lbctl engines cancel-install` → `engines.cancel_install`.

use clap::Args;
use serde_json::{Value, json};

/// End the download of the engine that is being installed.
#[derive(Debug, Args)]
pub(crate) struct CancelInstallArgs {}

impl CancelInstallArgs {
    /// The API request.
    pub(crate) fn request(&self) -> (&'static str, Value) {
        ("engines.cancel_install", json!({}))
    }
}
