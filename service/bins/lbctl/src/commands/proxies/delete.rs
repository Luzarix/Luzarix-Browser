//! `lbctl proxies delete` → `proxies.delete`.

use clap::Args;
use serde_json::{Value, json};

/// Delete a proxy.
#[derive(Debug, Args)]
pub(crate) struct DeleteArgs {
    /// Proxy id.
    pub(crate) proxy: String,
    /// Remove it from the profiles that use it.
    #[arg(long)]
    pub(crate) detach: bool,
}

impl DeleteArgs {
    /// The API request.
    pub(crate) fn request(&self) -> (&'static str, Value) {
        (
            "proxies.delete",
            json!({"proxy": self.proxy, "detach": self.detach}),
        )
    }
}
