//! `proxies.add`.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::info::{ProxyInfo, ProxyUrl};

lb_rpc::method!(
    /// Adds a proxy; the password goes to the service's secrets.
    ProxiesAdd, "proxies.add", ProxyAddParams => ProxyInfo
);

/// Params of `proxies.add`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ProxyAddParams {
    /// The proxy.
    pub url: ProxyUrl,
    /// Name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Tags.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tags: Vec<String>,
    /// URL that changes the exit IP.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rotate_url: Option<String>,
}
