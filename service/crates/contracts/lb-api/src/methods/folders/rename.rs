//! `folders.rename`.

use lb_profile_schema::profile::FolderName;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::info::FolderInfo;

lb_rpc::method!(
    /// Gives a folder another name, for all of its profiles, running ones too; `conflict` when another folder has it.
    FoldersRename, "folders.rename", FolderRenameParams => FolderInfo
);

/// Params of `folders.rename`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct FolderRenameParams {
    /// The folder, by its name (upper and lower case do not matter).
    pub folder: FolderName,
    /// Its name from now on.
    pub name: FolderName,
    /// Also when profiles in it were created by another client.
    #[serde(default)]
    pub force: bool,
}
