//! `extensions.library.*`: the packages kept in the service's data folder, once for every profile.

use lb_rpc::Empty;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

lb_rpc::method!(
    /// Packages installed from a file or a folder before; `extensions.install` takes them by their id.
    ExtensionsLibraryList, "extensions.library.list", Empty => PackageList
);
lb_rpc::method!(
    /// Forgets a package. Profiles keep what they have: every one of them has its own copy.
    ExtensionsLibraryRemove, "extensions.library.remove", PackageTarget => Empty
);

/// Id of a package in the library: the beginning of the hash of its files.
#[derive(
    Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, JsonSchema,
)]
#[serde(transparent)]
pub struct PackageId(#[schemars(regex(pattern = r"^[0-9a-f]{32}$"))] pub String);

/// Result of `extensions.library.list`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PackageList {
    /// The packages, by name.
    pub packages: Vec<PackageInfo>,
}

/// A package of the library.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PackageInfo {
    /// Id.
    pub package: PackageId,
    /// Name.
    pub name: String,
    /// Version.
    pub version: String,
    /// Icon as a `data:` URL.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub icon: Option<String>,
    /// Size of its files.
    pub size_bytes: u64,
}

/// Params that name a package.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PackageTarget {
    /// The package.
    pub package: PackageId,
}
