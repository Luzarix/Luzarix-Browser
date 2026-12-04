//! Events of engines.

use lb_profile_schema::EngineVersion;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// `engine.update_available`: a newer engine was published (update policy `notify`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct EngineUpdateAvailable {
    /// The version.
    pub version: EngineVersion,
}
lb_rpc::event!(EngineUpdateAvailable, "engine.update_available");

/// `engine.install_progress`: progress of `engines.install` or of an automatic update.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct EngineInstallProgress {
    /// The version being installed.
    pub version: EngineVersion,
    /// Bytes done.
    pub done_bytes: u64,
    /// Bytes in all, when known.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub total_bytes: Option<u64>,
}
lb_rpc::event!(EngineInstallProgress, "engine.install_progress");
