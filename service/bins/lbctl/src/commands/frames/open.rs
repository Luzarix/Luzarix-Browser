//! `lbctl frames open` → `frames.open`.

use clap::Args;
use serde_json::{Value, json};

use crate::commands::without_nulls;

/// Deliver a page's frames until Ctrl+C; prints the ring's name.
#[derive(Debug, Args)]
pub(crate) struct OpenArgs {
    /// Profile id or name.
    pub(crate) profile: String,
    /// `ring` (default) or `texture`.
    #[arg(long)]
    pub(crate) kind: Option<String>,
    /// Frames per second at most.
    #[arg(long)]
    pub(crate) fps: Option<u16>,
    /// Page id; the active page by default.
    #[arg(long)]
    pub(crate) page: Option<String>,
}

impl OpenArgs {
    /// The API request.
    pub(crate) fn request(&self) -> (&'static str, Value) {
        let params = json!({
            "profile": self.profile,
            "page": self.page,
            "kind": self.kind.as_deref().unwrap_or("ring"),
            "max_fps": self.fps,
        });
        ("frames.open", without_nulls(params))
    }
}
