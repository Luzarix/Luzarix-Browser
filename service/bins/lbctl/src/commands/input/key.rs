//! `lbctl input key` → `input.key`.

use clap::Args;
use serde_json::{Value, json};

use crate::commands::without_nulls;

/// Press and release a key (`Enter`, `a`, `ArrowLeft`).
#[derive(Debug, Args)]
pub(crate) struct KeyArgs {
    /// Profile id or name.
    pub(crate) profile: String,
    /// Key value.
    pub(crate) key: String,
    /// Page id; the active page by default.
    #[arg(long)]
    pub(crate) page: Option<String>,
}

impl KeyArgs {
    /// The API request.
    pub(crate) fn request(&self) -> (&'static str, Value) {
        let params = json!({
            "profile": self.profile,
            "page": self.page,
            "event": {"action": "press", "key": self.key},
        });
        ("input.key", without_nulls(params))
    }
}
