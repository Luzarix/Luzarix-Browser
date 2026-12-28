//! `folders.delete`.

use lb_profile_schema::profile::FolderName;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

lb_rpc::method!(
    /// Removes a folder. Its profiles stay, in no folder, running ones too.
    FoldersDelete, "folders.delete", FolderDeleteParams => FolderDeleted
);

/// Params of `folders.delete`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct FolderDeleteParams {
    /// The folder, by its name (upper and lower case do not matter).
    pub folder: FolderName,
    /// Also when profiles in it were created by another client.
    #[serde(default)]
    pub force: bool,
}

/// Result of `folders.delete`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct FolderDeleted {
    /// Profiles that were in it.
    pub profiles: u64,
}
