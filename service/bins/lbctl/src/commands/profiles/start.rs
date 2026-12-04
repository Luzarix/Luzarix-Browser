//! `lbctl profiles start` → `profiles.start`.

use clap::Args;
use serde_json::{Value, json};

use crate::commands::without_nulls;

/// Start a profile.
#[derive(Debug, Args)]
pub(crate) struct StartArgs {
    /// Profile id or name.
    pub(crate) profile: String,
    /// Window mode (`offscreen`, `visible`).
    #[arg(long)]
    pub(crate) window: Option<String>,
}

impl StartArgs {
    /// The API request.
    pub(crate) fn request(&self) -> (&'static str, Value) {
        (
            "profiles.start",
            without_nulls(json!({"profile": self.profile, "window_mode": self.window})),
        )
    }
}
