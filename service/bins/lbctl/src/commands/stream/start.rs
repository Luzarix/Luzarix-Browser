//! `lbctl stream start` → `stream.start`.

use clap::Args;
use serde_json::{Value, json};

use crate::commands::{absolute, without_nulls};

/// Start an H.264 stream; prints its WebSocket URL.
#[derive(Debug, Args)]
pub(crate) struct StartArgs {
    /// Profile id or name.
    pub(crate) profile: String,
    /// Frames per second.
    #[arg(long)]
    pub(crate) fps: Option<u16>,
    /// Write the stream to this file instead of a WebSocket.
    #[arg(long)]
    pub(crate) file: Option<String>,
    /// Page id; the active page by default.
    #[arg(long)]
    pub(crate) page: Option<String>,
}

impl StartArgs {
    /// The API request.
    pub(crate) fn request(&self) -> (&'static str, Value) {
        let params = json!({
            "profile": self.profile,
            "page": self.page,
            "fps": self.fps,
            "to": self.file.as_deref().map(|file| json!({"file": absolute(file)})),
        });
        ("stream.start", without_nulls(params))
    }
}
