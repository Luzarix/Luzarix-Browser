//! `service.shutdown`.

use lb_rpc::Empty;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

lb_rpc::method!(
    /// Stops the service; `busy` while profiles run, unless `stop_profiles`.
    ServiceShutdown, "service.shutdown", ShutdownParams => Empty
);

/// Params of `service.shutdown`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[derive(Default)]
pub struct ShutdownParams {
    /// Stop running profiles first (cleanly, keeping their sessions).
    #[serde(default)]
    pub stop_profiles: bool,
}
