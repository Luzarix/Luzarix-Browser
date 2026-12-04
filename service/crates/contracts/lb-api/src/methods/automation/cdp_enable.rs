//! `automation.cdp.enable`.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::common::selectors::ProfileTarget;

lb_rpc::method!(
    /// Opens the hardened CDP endpoint of a running profile on 127.0.0.1 with a random token path. CDP leaves more
    /// traces than the native API; prefer the native API for mass work.
    AutomationCdpEnable, "automation.cdp.enable", ProfileTarget => CdpEndpoint
);

/// Result of `automation.cdp.enable`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct CdpEndpoint {
    /// WebSocket URL for Playwright, Puppeteer and the like.
    pub ws_url: String,
}
