//! `engines.install`.

use lb_profile_schema::EngineVersion;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::info::EngineInfo;
use crate::common::delivery::FilePath;

lb_rpc::method!(
    /// Downloads and installs a release (checked against its signed manifest), or installs a local development
    /// build as `dev` (replacing the previous one). Progress follows as `engine.install_progress`.
    EnginesInstall, "engines.install", EngineInstallParams => EngineInfo
);

/// Params of `engines.install`: at most one of `version` and `dev_path`. Neither means the newest release; on a computer
/// without an engine the newest one that has reached every profile (`engine_pace` of the settings), if there is one.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[derive(Default)]
pub struct EngineInstallParams {
    /// A release version.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub version: Option<EngineVersion>,
    /// Folder of a local development build.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dev_path: Option<FilePath>,
}
