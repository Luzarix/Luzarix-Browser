//! `proxies.update`.

use lb_profile_schema::network::ProxyId;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::info::{ProxyInfo, ProxyUrl};

lb_rpc::method!(
    /// Changes a proxy; every given member replaces the stored one. Running profiles use it from their next
    /// connection.
    ProxiesUpdate, "proxies.update", ProxyUpdateParams => ProxyInfo
);

/// Params of `proxies.update`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ProxyUpdateParams {
    /// The proxy.
    pub proxy: ProxyId,
    /// Address and credentials.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub url: Option<ProxyUrl>,
    /// Name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Tags.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tags: Option<Vec<String>>,
    /// URL that changes the exit IP.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rotate_url: Option<String>,
}
