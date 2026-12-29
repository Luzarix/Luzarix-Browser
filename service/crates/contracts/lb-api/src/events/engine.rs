//! Events of engines.

use lb_profile_schema::EngineVersion;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::methods::engines::install_state::EngineInstallState;

/// `engine.update_available`: a newer engine was published (update policy `notify`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct EngineUpdateAvailable {
    /// The version.
    pub version: EngineVersion,
    /// Its Luzarix build number.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub build: Option<u32>,
}
lb_rpc::event!(EngineUpdateAvailable, "engine.update_available");

/// `engine.withdrawn`: an installed release was taken back, told once per release. No profile moves to it any more.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct EngineWithdrawn {
    /// The version.
    pub version: EngineVersion,
    /// Its Luzarix build number.
    pub build: u32,
    /// Why, in English.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
}
lb_rpc::event!(EngineWithdrawn, "engine.withdrawn");

/// `engine.install_progress`: bytes received by `engines.install` or by an automatic update. `engine.install_state` tells
/// the rest: what is being done, and how it ended.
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

// `engine.install_state`: an installation began, went on or ended.
lb_rpc::event!(EngineInstallState, "engine.install_state");
