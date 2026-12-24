//! `extensions.install`.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::library::PackageId;
use super::list::ExtensionInfo;
use crate::common::delivery::FilePath;
use crate::common::selectors::ProfileSelector;

lb_rpc::method!(
    /// Installs an extension into a profile, running or stopped: from an unpacked folder, a `.crx` or a `.zip` file, or
    /// from the library. The files are kept in the library and the profile gets a copy, so the source may go away. An
    /// installed one is brought to the given version; an older version than the installed one is a `conflict`.
    ExtensionsInstall, "extensions.install", InstallParams => ExtensionInfo
);

/// Params of `extensions.install`: `path` or `package`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct InstallParams {
    /// The profile.
    pub profile: ProfileSelector,
    /// Act on a profile created by another client.
    #[serde(default)]
    pub force: bool,
    /// Folder with a `manifest.json`, a `.crx` or a `.zip` file.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub path: Option<FilePath>,
    /// A package of the library.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub package: Option<PackageId>,
    /// Enable it.
    #[serde(default = "on")]
    pub enable: bool,
    /// Pin its button to the toolbar; without it the button stays as it is (in the extensions menu at first).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pin: Option<bool>,
}

fn on() -> bool {
    true
}
