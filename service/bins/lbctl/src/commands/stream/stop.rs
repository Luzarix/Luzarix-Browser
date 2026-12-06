//! `lbctl stream stop` → `stream.stop`.

use clap::Args;
use serde_json::{Value, json};

use crate::commands::without_nulls;

/// Stop a stream.
#[derive(Debug, Args)]
pub(crate) struct StopArgs {
    /// Profile id or name.
    pub(crate) profile: String,
    /// Stream id.
    pub(crate) stream: String,
}

impl StopArgs {
    /// The API request.
    pub(crate) fn request(&self) -> (&'static str, Value) {
        let params = json!({
            "profile": self.profile,
            "stream": self.stream,
        });
        ("stream.stop", without_nulls(params))
    }
}
