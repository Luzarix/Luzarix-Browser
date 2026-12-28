//! `folders.create`.

use lb_profile_schema::profile::{FolderName, ProfileColor};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::info::FolderInfo;

lb_rpc::method!(
    /// Makes an empty folder; `conflict` on a taken name. A folder named by a profile needs no call.
    FoldersCreate, "folders.create", FolderCreateParams => FolderInfo
);

/// Params of `folders.create`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct FolderCreateParams {
    /// Its name; spaces at the ends are left out.
    pub name: FolderName,
    /// Colour mark.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub color: Option<ProfileColor>,
}
