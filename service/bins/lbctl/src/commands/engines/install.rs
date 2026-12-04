//! `lbctl engines install` → `engines.install`.

use clap::Args;
use serde_json::{Value, json};

use crate::commands::without_nulls;

/// Install a release (the newest by default) or a local development build.
#[derive(Debug, Args)]
pub(crate) struct InstallArgs {
    /// A release version.
    #[arg(long, conflicts_with = "dev_path")]
    pub(crate) version: Option<String>,
    /// Folder of a local development build (`out/<config>` with the engine executable).
    #[arg(long)]
    pub(crate) dev_path: Option<String>,
}

impl InstallArgs {
    /// The API request.
    pub(crate) fn request(&self) -> (&'static str, Value) {
        let dev_path = self.dev_path.as_ref().map(|path| {
            std::path::absolute(path)
                .map_or_else(|_| path.clone(), |p| p.to_string_lossy().into_owned())
        });
        (
            "engines.install",
            without_nulls(json!({"version": self.version, "dev_path": dev_path})),
        )
    }
}
