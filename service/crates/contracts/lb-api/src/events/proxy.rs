//! Events of proxies.

use lb_profile_schema::network::ProxyId;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::methods::proxies::info::ProxyFailure;

/// `proxy.health`: a proxy in use stopped or started answering.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ProxyHealth {
    /// The proxy.
    pub proxy: ProxyId,
    /// It answers.
    pub ok: bool,
    /// Round trip.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub latency_ms: Option<u32>,
    /// What went wrong.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason: Option<ProxyFailure>,
    /// Why it failed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}
lb_rpc::event!(ProxyHealth, "proxy.health");

/// `proxy.changed`: proxies were added, changed or removed (`proxies.list` has the list as it is now).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ProxiesChanged {
    /// Client whose call caused it; absent when the service itself did.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub by: Option<String>,
}
lb_rpc::event!(ProxiesChanged, "proxy.changed");
