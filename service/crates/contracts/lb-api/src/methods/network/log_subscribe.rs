//! `network.log.subscribe`.

use lb_rpc::Empty;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::common::selectors::ProfileSelector;

lb_rpc::method!(
    /// Turns the `network.request` events of a profile on or off for this connection (URL, method, status,
    /// timings; never bodies): the requests of its pages and of its dedicated, shared and service workers.
    NetworkLogSubscribe, "network.log.subscribe", LogSubscribeParams => Empty
);

/// Params of `network.log.subscribe`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct LogSubscribeParams {
    /// The profile.
    pub profile: ProfileSelector,
    /// On or off.
    pub enabled: bool,
    /// Only URLs containing this text.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub url_contains: Option<String>,
}
