//! `lbctl profiles create` → `profiles.create`.

use clap::Args;
use serde_json::{Value, json};

use crate::commands::without_nulls;

/// Create a profile (a generated device model).
#[derive(Debug, Args)]
pub(crate) struct CreateArgs {
    /// Name.
    pub(crate) name: String,
    /// Folder.
    #[arg(long)]
    pub(crate) folder: Option<String>,
    /// Tags.
    #[arg(long = "tag")]
    pub(crate) tags: Vec<String>,
    /// Proxy URL (`socks5://user:pass@host:port`), added to the proxy list.
    #[arg(long)]
    pub(crate) proxy: Option<String>,
    /// Target OS of the generated model (`windows`, `macos`).
    #[arg(long)]
    pub(crate) os: Option<String>,
}

impl CreateArgs {
    /// The API request.
    pub(crate) fn request(&self) -> (&'static str, Value) {
        (
            "profiles.create",
            without_nulls(json!({
                "meta": {"name": self.name, "tags": self.tags, "folder": self.folder},
                "device": {"generate": {"os": self.os}},
                "proxy_url": self.proxy,
            })),
        )
    }
}
