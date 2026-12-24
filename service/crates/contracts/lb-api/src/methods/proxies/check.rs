//! `proxies.check`.

use lb_profile_schema::network::ProxyId;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::info::{ProxyCheck, ProxyUrl};

lb_rpc::method!(
    /// Checks a listed proxy (the result is stored) or a URL: exit IP and country, latency, UDP, DNS, IPv6.
    ProxiesCheck, "proxies.check", ProxyCheckParams => ProxyCheck
);

/// Params of `proxies.check`: exactly one of `proxy` and `url`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ProxyCheckParams {
    /// A listed proxy.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub proxy: Option<ProxyId>,
    /// A proxy that is not listed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub url: Option<ProxyUrl>,
    /// The service asked for the exit IP (an `http` or `https` URL that answers with the caller's address), instead of
    /// the ones of the settings.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub service: Option<String>,
}
