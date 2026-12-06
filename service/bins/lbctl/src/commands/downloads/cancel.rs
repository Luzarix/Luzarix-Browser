//! `lbctl downloads cancel` → `downloads.cancel`.

use clap::Args;
use serde_json::{Value, json};

use crate::commands::without_nulls;

/// Cancel a download.
#[derive(Debug, Args)]
pub(crate) struct CancelArgs {
    /// Profile id or name.
    pub(crate) profile: String,
    /// Download id.
    pub(crate) download: String,
}

impl CancelArgs {
    /// The API request.
    pub(crate) fn request(&self) -> (&'static str, Value) {
        let params = json!({
            "profile": self.profile,
            "download": self.download,
        });
        ("downloads.cancel", without_nulls(params))
    }
}
