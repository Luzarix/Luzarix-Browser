//! `proxies.rotate`.

use lb_profile_schema::network::ProxyId;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::info::ProxyCheck;

lb_rpc::method!(
    /// Calls the proxy's rotation link (a mobile proxy changes its exit IP), then checks the proxy again.
    ProxiesRotate, "proxies.rotate", ProxyRotateParams => ProxyCheck
);

/// Params of `proxies.rotate`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ProxyRotateParams {
    /// A listed proxy with a rotation link.
    pub proxy: ProxyId,
}
