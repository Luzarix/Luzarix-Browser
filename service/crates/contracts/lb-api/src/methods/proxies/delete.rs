//! `proxies.delete`.

use lb_profile_schema::network::ProxyId;
use lb_rpc::Empty;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

lb_rpc::method!(
    /// Deletes a proxy; `conflict` while profiles use it, unless `detach`.
    ProxiesDelete, "proxies.delete", ProxyDeleteParams => Empty
);

/// Params of `proxies.delete`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ProxyDeleteParams {
    /// The proxy.
    pub proxy: ProxyId,
    /// Remove it from the stopped profiles that use it (they are left without a proxy).
    #[serde(default)]
    pub detach: bool,
}
