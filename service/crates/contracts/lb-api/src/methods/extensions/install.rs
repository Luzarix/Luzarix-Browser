//! `extensions.install`.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::list::ExtensionInfo;
use crate::common::delivery::FilePath;
use crate::common::selectors::ProfileSelector;

lb_rpc::method!(
    /// Installs an extension from an unpacked folder or a `.crx` file into a stopped profile.
    ExtensionsInstall, "extensions.install", InstallParams => ExtensionInfo
);

/// Params of `extensions.install`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct InstallParams {
    /// The profile.
    pub profile: ProfileSelector,
    /// Folder or `.crx` file.
    pub path: FilePath,
    /// Enable it.
    #[serde(default = "on")]
    pub enable: bool,
}

fn on() -> bool {
    true
}
