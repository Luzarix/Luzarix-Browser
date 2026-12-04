//! `lbctl fingerprint generate` → `fingerprint.generate`.

use clap::Args;
use serde_json::{Value, json};

use crate::commands::without_nulls;

/// Generate a device model (not saved).
#[derive(Debug, Args)]
pub(crate) struct GenerateArgs {
    /// Target OS of the generated model (`windows`, `macos`; default: this computer's).
    #[arg(long)]
    pub(crate) os: Option<String>,
    /// Country the device should fit (`DE`): language, fonts and voices follow it.
    #[arg(long)]
    pub(crate) country: Option<String>,
    /// `desktop` or `laptop`.
    #[arg(long)]
    pub(crate) class: Option<String>,
    /// Take this computer's real values.
    #[arg(long)]
    pub(crate) like_host: bool,
}

impl GenerateArgs {
    /// The API request.
    pub(crate) fn request(&self) -> (&'static str, Value) {
        (
            "fingerprint.generate",
            without_nulls(
                json!({"os": self.os, "country": self.country, "class": self.class, "like_host": self.like_host}),
            ),
        )
    }
}
