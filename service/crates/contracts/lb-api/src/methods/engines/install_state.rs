//! `engines.install_state`, and the payload of `engine.install_state`.

use lb_profile_schema::EngineVersion;
use lb_rpc::Empty;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::ErrorObject;

lb_rpc::method!(
    /// Where the installation of an engine stands, whoever asked for it, or how the last one since the service's start
    /// ended. Every change follows as `engine.install_state`.
    EnginesInstallState, "engines.install_state", Empty => EngineInstallState
);

/// The installation of an engine.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct EngineInstallState {
    /// Where it stands.
    pub stage: InstallStage,
    /// The engine; absent before the release channel has answered.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub version: Option<EngineVersion>,
    /// Its Luzarix build number.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub build: Option<u32>,
    /// Bytes of this stage done: received while `downloading`, written while `unpacking`.
    #[serde(default)]
    pub done_bytes: u64,
    /// Bytes of this stage in all, when known.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub total_bytes: Option<u64>,
    /// No engine is installed: profiles that are started wait for this one.
    #[serde(default)]
    pub missing: bool,
    /// Why it failed, as `engines.install` answers it (`failed`); the detail `cancelled`: somebody ended the download.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error: Option<ErrorObject>,
}

/// The stages of an installation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum InstallStage {
    /// Nothing is being installed.
    #[default]
    Idle,
    /// The release channel is asked for the engine.
    Checking,
    /// The engine is on its way; what arrives is compared with the signed manifest.
    Downloading,
    /// The engine is written to its folder.
    Unpacking,
    /// The engine is there.
    Installed,
    /// It did not come (`error`).
    Failed,
}

impl InstallStage {
    /// Whether an engine is on its way.
    pub fn is_under_way(self) -> bool {
        matches!(self, Self::Checking | Self::Downloading | Self::Unpacking)
    }
}
