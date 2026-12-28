//! A folder of profiles.

use lb_profile_schema::profile::{FolderName, ProfileColor};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// A folder.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct FolderInfo {
    /// Its name; two folders never differ in upper and lower case alone.
    pub name: FolderName,
    /// Colour mark.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub color: Option<ProfileColor>,
    /// Profiles in it.
    pub profiles: u64,
}
