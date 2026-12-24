//! `lbctl profiles export-preview` → `profiles.export_preview`.

use clap::Args;
use serde_json::{Value, json};

/// Sizes by part and by site of what an export would take.
#[derive(Debug, Args)]
pub(crate) struct ExportPreviewArgs {
    /// Profiles (ids or names).
    #[arg(required = true)]
    pub(crate) profiles: Vec<String>,
}

impl ExportPreviewArgs {
    /// The API request.
    pub(crate) fn request(&self) -> (&'static str, Value) {
        (
            "profiles.export_preview",
            json!({"profiles": self.profiles}),
        )
    }
}
