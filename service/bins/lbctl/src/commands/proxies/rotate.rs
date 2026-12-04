//! `lbctl proxies rotate` → `proxies.rotate`.

use clap::Args;
use serde_json::{Value, json};

/// Call a proxy's rotation link (a mobile proxy changes its IP) and check it again.
#[derive(Debug, Args)]
pub(crate) struct RotateArgs {
    /// Proxy id.
    pub(crate) proxy: String,
}

impl RotateArgs {
    /// The API request.
    pub(crate) fn request(&self) -> (&'static str, Value) {
        ("proxies.rotate", json!({"proxy": self.proxy}))
    }
}
