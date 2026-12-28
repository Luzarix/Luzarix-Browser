//! `engines.cancel_install`.

use lb_rpc::Empty;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

lb_rpc::method!(
    /// Ends the download of the engine that is being installed, whoever asked for it; whoever waits for the
    /// installation gets `engine_unavailable` with the detail `cancelled`. An engine that has arrived is installed.
    EnginesCancelInstall, "engines.cancel_install", Empty => EngineInstallCancelled
);

/// Result of `engines.cancel_install`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct EngineInstallCancelled {
    /// Whether a download was running.
    pub cancelled: bool,
}
