//! `lbctl engines install-state` → `engines.install_state`.

use clap::Args;
use serde_json::{Value, json};

/// Where the installation of an engine stands.
#[derive(Debug, Args)]
pub(crate) struct InstallStateArgs {}

impl InstallStateArgs {
    /// The API request.
    pub(crate) fn request(&self) -> (&'static str, Value) {
        ("engines.install_state", json!({}))
    }
}
