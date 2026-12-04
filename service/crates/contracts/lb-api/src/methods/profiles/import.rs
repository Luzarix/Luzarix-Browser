//! `profiles.import`.

use lb_profile_schema::EngineVersion;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::info::ProfileSummary;
use crate::common::delivery::FilePath;

lb_rpc::method!(
    /// Imports a transfer file: checks it, updates the engine when the file needs a newer one, unpacks into a
    /// temporary folder and moves it in atomically. Progress follows as `profile.import_progress`.
    ProfilesImport, "profiles.import", ImportParams => ImportResult
);

/// Params of `profiles.import`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ImportParams {
    /// The `.lbprofile` file.
    pub path: FilePath,
    /// Password, for a file protected by one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub password: Option<String>,
    /// What to do with a profile that already exists here.
    #[serde(default)]
    pub on_conflict: OnConflict,
    /// Enable the extensions the profiles carry.
    #[serde(default)]
    pub enable_extensions: bool,
}

/// What to do with a profile that already exists.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum OnConflict {
    /// Replace it when the file's revision is newer; keep it otherwise.
    #[default]
    Update,
    /// Add the file's profile as a copy under a new id.
    Copy,
}

/// Result of `profiles.import`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ImportResult {
    /// Imported or updated profiles.
    pub profiles: Vec<ProfileSummary>,
    /// Engine installed because the file needed it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub engine_installed: Option<EngineVersion>,
}
