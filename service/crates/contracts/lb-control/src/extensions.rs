//! Extensions of an open profile (service → engine). The service checks a package, works out its id and key and lays
//! its files into the profile's folder; the engine's own installer takes them from there, so the result is an
//! installed extension like any other.

use lb_api::common::delivery::FilePath;
use lb_profile_schema::ProfileId;
use lb_profile_schema::start::ExtensionId;
use lb_rpc::Empty;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::contexts::ContextTarget;

lb_rpc::method!(
    /// Installed extensions, without the browser's own.
    EngineExtensionsList, "extensions.list", ContextTarget => InstalledExtensions
);
lb_rpc::method!(
    /// Installs a package; its folder is moved into the profile. Answers when the extension is installed.
    EngineExtensionsInstall, "extensions.install", PackageInstallParams => InstalledExtension
);
lb_rpc::method!(
    /// Switches an extension on or off, pins it or takes it off the toolbar.
    EngineExtensionsUpdate, "extensions.update", ExtensionSwitchParams => InstalledExtension
);
lb_rpc::method!(
    /// Removes an extension with its data.
    EngineExtensionsRemove, "extensions.remove", ExtensionTarget => Empty
);

/// Files of an extension that the engine may move into the profile.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ExtensionPackage {
    /// Its id: what `key` gives.
    pub id: ExtensionId,
    /// Public key (base64, DER) that the id is made from; it goes into the installed manifest as Chrome puts it there.
    pub key: String,
    /// The unpacked files.
    pub folder: FilePath,
    /// The package was signed by the Chrome Web Store.
    #[serde(default)]
    pub from_store: bool,
}

/// What was changed about a closed profile's extensions; the engine does it before the first page opens.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ExtensionChanges {
    /// Removed ones.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub remove: Vec<ExtensionId>,
    /// Packages to install.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub install: Vec<ExtensionPackage>,
    /// Put on the toolbar.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub pin: Vec<ExtensionId>,
    /// Taken off the toolbar.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub unpin: Vec<ExtensionId>,
}

impl ExtensionChanges {
    /// Whether there is nothing to do.
    pub fn is_empty(&self) -> bool {
        self.remove.is_empty()
            && self.install.is_empty()
            && self.pin.is_empty()
            && self.unpin.is_empty()
    }
}

/// Result of `extensions.list`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct InstalledExtensions {
    /// The extensions.
    pub extensions: Vec<InstalledExtension>,
}

/// An extension as the engine has it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct InstalledExtension {
    /// Id.
    pub id: ExtensionId,
    /// Name.
    pub name: String,
    /// Version.
    pub version: String,
    /// On.
    pub enabled: bool,
    /// Its button is on the toolbar.
    pub pinned: bool,
    /// Its files.
    pub folder: FilePath,
}

/// Params of `extensions.install`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PackageInstallParams {
    /// The profile.
    pub profile: ProfileId,
    /// The package.
    pub package: ExtensionPackage,
    /// Switch it on.
    pub enable: bool,
    /// Its place on the toolbar; as it is when left out.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pin: Option<bool>,
}

/// Params of `extensions.update`: what is not given stays as it is.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ExtensionSwitchParams {
    /// The profile.
    pub profile: ProfileId,
    /// The extension.
    pub extension: ExtensionId,
    /// On or off.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub enabled: Option<bool>,
    /// On the toolbar or not.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pinned: Option<bool>,
}

/// Params that name an extension.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ExtensionTarget {
    /// The profile.
    pub profile: ProfileId,
    /// The extension.
    pub extension: ExtensionId,
}
