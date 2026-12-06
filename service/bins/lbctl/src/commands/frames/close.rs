//! `lbctl frames close` → `frames.close`.

use clap::Args;
use serde_json::{Value, json};

use crate::commands::without_nulls;

/// Stop a frame delivery.
#[derive(Debug, Args)]
pub(crate) struct CloseArgs {
    /// Profile id or name.
    pub(crate) profile: String,
    /// Delivery id.
    pub(crate) frames: String,
}

impl CloseArgs {
    /// The API request.
    pub(crate) fn request(&self) -> (&'static str, Value) {
        let params = json!({
            "profile": self.profile,
            "frames": self.frames,
        });
        ("frames.close", without_nulls(params))
    }
}
