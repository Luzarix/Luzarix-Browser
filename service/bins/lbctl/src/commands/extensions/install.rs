//! `lbctl extensions install` → `extensions.install`.

use clap::Args;
use serde_json::{Value, json};

use crate::commands::{absolute, without_nulls};

/// Install an extension from a folder, a file or the library.
#[derive(Debug, Args)]
pub(crate) struct InstallArgs {
    /// Profile id or name.
    pub(crate) profile: String,
    /// Folder with a manifest.json, a .crx or a .zip file.
    #[arg(required_unless_present = "package", conflicts_with = "package")]
    pub(crate) path: Option<String>,
    /// Package of the library (`lbctl extensions library`) instead of a path.
    #[arg(long)]
    pub(crate) package: Option<String>,
    /// Install it switched off.
    #[arg(long)]
    pub(crate) off: bool,
    /// Pin its button to the toolbar.
    #[arg(long)]
    pub(crate) pin: bool,
    /// Act on a profile created by another client.
    #[arg(long)]
    pub(crate) force: bool,
}

impl InstallArgs {
    /// The API request.
    pub(crate) fn request(&self) -> (&'static str, Value) {
        let params = json!({
            "profile": self.profile,
            "path": self.path.as_deref().map(absolute),
            "package": self.package,
            "enable": !self.off,
            "pin": self.pin.then_some(true),
            "force": self.force,
        });
        ("extensions.install", without_nulls(params))
    }
}
