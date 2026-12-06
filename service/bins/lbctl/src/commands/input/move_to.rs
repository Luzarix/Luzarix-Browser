//! `lbctl input move-to` → `input.move_to`.

use clap::Args;
use serde_json::{Value, json};

use crate::commands::without_nulls;

/// Move the pointer to a point.
#[derive(Debug, Args)]
pub(crate) struct MoveToArgs {
    /// Profile id or name.
    pub(crate) profile: String,
    /// Viewport x.
    pub(crate) x: f64,
    /// Viewport y.
    pub(crate) y: f64,
    /// Straight to the point, no natural path.
    #[arg(long)]
    pub(crate) direct: bool,
    /// Page id; the active page by default.
    #[arg(long)]
    pub(crate) page: Option<String>,
}

impl MoveToArgs {
    /// The API request.
    pub(crate) fn request(&self) -> (&'static str, Value) {
        let params = json!({
            "profile": self.profile,
            "page": self.page,
            "x": self.x,
            "y": self.y,
            "humanize": self.direct.then_some(false),
        });
        ("input.move_to", without_nulls(params))
    }
}
