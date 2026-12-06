//! `lbctl input wheel` → `input.wheel`.

use clap::Args;
use serde_json::{Value, json};

use crate::commands::without_nulls;

/// Scroll by a number of pixels (negative: up).
#[derive(Debug, Args)]
pub(crate) struct WheelArgs {
    /// Profile id or name.
    pub(crate) profile: String,
    /// Vertical pixels.
    pub(crate) delta_y: f64,
    /// Pointer x (the viewport's middle by default).
    #[arg(long)]
    pub(crate) x: Option<f64>,
    /// Pointer y.
    #[arg(long)]
    pub(crate) y: Option<f64>,
    /// Page id; the active page by default.
    #[arg(long)]
    pub(crate) page: Option<String>,
}

impl WheelArgs {
    /// The API request.
    pub(crate) fn request(&self) -> (&'static str, Value) {
        let params = json!({
            "profile": self.profile,
            "page": self.page,
            "event": {"x": self.x.unwrap_or(400.0), "y": self.y.unwrap_or(300.0), "delta_y": self.delta_y},
        });
        ("input.wheel", without_nulls(params))
    }
}
