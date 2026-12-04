//! `lbctl proxies add` → `proxies.add`.

use clap::Args;
use serde_json::{Value, json};

use crate::commands::without_nulls;

/// Add a proxy.
#[derive(Debug, Args)]
pub(crate) struct AddArgs {
    /// `protocol://[user:pass@]host:port`.
    pub(crate) url: String,
    /// Name.
    #[arg(long)]
    pub(crate) name: Option<String>,
}

impl AddArgs {
    /// The API request.
    pub(crate) fn request(&self) -> (&'static str, Value) {
        (
            "proxies.add",
            without_nulls(json!({"url": self.url, "name": self.name})),
        )
    }
}
