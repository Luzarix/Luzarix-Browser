//! `lbctl tracer at` → `tracer.at_point`.

use clap::Args;
use serde_json::{Value, json};

use crate::commands::without_nulls;

/// The topmost node at a viewport point.
#[derive(Debug, Args)]
pub(crate) struct AtArgs {
    /// Profile id or name.
    pub(crate) profile: String,
    /// X in the viewport (CSS pixels).
    pub(crate) x: f64,
    /// Y in the viewport (CSS pixels).
    pub(crate) y: f64,
    /// Page id; the active page by default.
    #[arg(long)]
    pub(crate) page: Option<String>,
}

impl AtArgs {
    /// The API request.
    pub(crate) fn request(&self) -> (&'static str, Value) {
        let params = json!({"profile": self.profile, "page": self.page, "x": self.x, "y": self.y});
        ("tracer.at_point", without_nulls(params))
    }
}
