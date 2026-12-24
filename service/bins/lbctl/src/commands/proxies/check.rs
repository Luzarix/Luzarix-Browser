//! `lbctl proxies check` → `proxies.check`.

use clap::Args;
use serde_json::{Value, json};

/// Check a listed proxy (by id) or a proxy URL: exit IP and place, latency, UDP, remote DNS, IPv6.
#[derive(Debug, Args)]
pub(crate) struct CheckArgs {
    /// Proxy id, or `protocol://[user:pass@]host:port`.
    pub(crate) proxy: String,
    /// The service asked for the exit IP instead of the settings' ones (an http or https URL).
    #[arg(long, value_name = "URL")]
    pub(crate) service: Option<String>,
}

impl CheckArgs {
    /// The API request.
    pub(crate) fn request(&self) -> (&'static str, Value) {
        let mut params = if self.proxy.contains("://") {
            json!({"url": self.proxy})
        } else {
            json!({"proxy": self.proxy})
        };
        if let Some(service) = &self.service {
            params["service"] = json!(service);
        }
        ("proxies.check", params)
    }
}
