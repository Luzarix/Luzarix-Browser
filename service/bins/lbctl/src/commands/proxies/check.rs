//! `lbctl proxies check` → `proxies.check`.

use clap::Args;
use serde_json::{Value, json};

/// Check a listed proxy (by id) or a proxy URL: exit IP and place, latency, UDP, remote DNS, IPv6.
#[derive(Debug, Args)]
pub(crate) struct CheckArgs {
    /// Proxy id, or `protocol://[user:pass@]host:port`.
    pub(crate) proxy: String,
}

impl CheckArgs {
    /// The API request.
    pub(crate) fn request(&self) -> (&'static str, Value) {
        let params = if self.proxy.contains("://") {
            json!({"url": self.proxy})
        } else {
            json!({"proxy": self.proxy})
        };
        ("proxies.check", params)
    }
}
