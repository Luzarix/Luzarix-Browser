//! `lbctl profiles create` → `profiles.create`.

use clap::Args;
use serde_json::{Value, json};

use crate::commands::without_nulls;

/// Create a profile with a generated device model.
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
    /// Go to the internet through the Tor network.
    #[arg(long, conflicts_with = "proxy")]
    pub(crate) tor: bool,
    /// The same, leaving the Tor network in this country (`DE`; `lbctl tor countries` lists them).
    #[arg(long, conflicts_with = "proxy")]
    pub(crate) tor_country: Option<String>,
    /// Target OS of the generated model (`windows`, `macos`; default: this computer's).
    #[arg(long)]
    pub(crate) os: Option<String>,
    /// Country the device should fit (`DE`): language, fonts and voices follow it.
    #[arg(long)]
    pub(crate) country: Option<String>,
    /// `desktop` or `laptop`.
    #[arg(long)]
    pub(crate) class: Option<String>,
    /// Take this computer's real values.
    #[arg(long)]
    pub(crate) like_host: bool,
}

impl CreateArgs {
    /// The API request.
    pub(crate) fn request(&self) -> (&'static str, Value) {
        let through_tor = self.tor || self.tor_country.is_some();
        let network = through_tor.then(|| json!({"tor": {"country": self.tor_country}}));
        (
            "profiles.create",
            without_nulls(json!({
                "meta": {"name": self.name, "tags": self.tags, "folder": self.folder},
                "device": {"generate": json!({"os": self.os, "country": self.country, "class": self.class, "like_host": self.like_host})},
                "proxy_url": self.proxy,
                "network": network,
            })),
        )
    }
}
