//! `folders.list`.

use lb_rpc::Empty;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::info::FolderInfo;

lb_rpc::method!(
    /// Every folder, the empty ones too, ordered by name.
    FoldersList, "folders.list", Empty => FolderList
);

/// Result of `folders.list`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct FolderList {
    /// The folders.
    pub folders: Vec<FolderInfo>,
}
