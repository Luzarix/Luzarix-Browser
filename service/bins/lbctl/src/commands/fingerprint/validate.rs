//! `lbctl fingerprint validate` → `fingerprint.validate`.

use clap::Args;
use serde_json::{Value, json};

use crate::commands::without_nulls;

/// Check a device model file (`lbp/1` device, or a whole profile whose `device` is taken).
#[derive(Debug, Args)]
pub(crate) struct ValidateArgs {
    /// The JSON file.
    pub(crate) file: String,
    /// The proxy's exit country, to check the language against.
    #[arg(long)]
    pub(crate) exit_country: Option<String>,
}

impl ValidateArgs {
    /// The API request (the file is read here; an unreadable file sends `null` and the service says why).
    pub(crate) fn request(&self) -> (&'static str, Value) {
        let document: Value = std::fs::read(&self.file)
            .ok()
            .and_then(|bytes| serde_json::from_slice(&bytes).ok())
            .unwrap_or(Value::Null);
        let device = document.get("device").cloned().unwrap_or(document);
        (
            "fingerprint.validate",
            without_nulls(json!({"device": device, "exit_country": self.exit_country})),
        )
    }
}
