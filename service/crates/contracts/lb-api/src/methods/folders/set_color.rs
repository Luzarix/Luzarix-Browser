//! `folders.set_color`.

use lb_profile_schema::profile::{FolderName, ProfileColor};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::info::FolderInfo;

lb_rpc::method!(
    /// Gives a folder a colour mark, or takes it away.
    FoldersSetColor, "folders.set_color", FolderColorParams => FolderInfo
);

/// Params of `folders.set_color`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct FolderColorParams {
    /// The folder, by its name (upper and lower case do not matter).
    pub folder: FolderName,
    /// The colour; absent means none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub color: Option<ProfileColor>,
}
