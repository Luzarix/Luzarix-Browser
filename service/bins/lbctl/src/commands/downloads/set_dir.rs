//! `lbctl downloads set-dir` → `downloads.set_dir`.

use clap::Args;
use serde_json::{Value, json};

use crate::commands::{absolute, without_nulls};

/// Save downloads into this folder.
#[derive(Debug, Args)]
pub(crate) struct SetDirArgs {
    /// Profile id or name.
    pub(crate) profile: String,
    /// Folder.
    pub(crate) path: String,
}

impl SetDirArgs {
    /// The API request.
    pub(crate) fn request(&self) -> (&'static str, Value) {
        let params = json!({
            "profile": self.profile,
            "path": absolute(&self.path),
        });
        ("downloads.set_dir", without_nulls(params))
    }
}
