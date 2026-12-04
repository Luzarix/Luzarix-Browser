//! `profiles.export`.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::common::delivery::FilePath;
use crate::common::selectors::ProfileSelector;
use crate::methods::transfer::identity::RecipientCode;

lb_rpc::method!(
    /// Writes stopped profiles to one encrypted, signed `.lbprofile` file (`lbx/1`). Progress follows as
    /// `profile.export_progress`.
    ProfilesExport, "profiles.export", ProfileExportParams => ExportResult
);

/// Params of `profiles.export`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ProfileExportParams {
    /// The profiles (all stopped).
    #[schemars(length(min = 1, max = 1000))]
    pub profiles: Vec<ProfileSelector>,
    /// File to write.
    pub to: FilePath,
    /// Optional parts.
    #[serde(default)]
    pub include: ExportInclude,
    /// How the file is encrypted.
    pub protect: Protection,
    /// Hand the profiles over (the sender's copy stops working until reclaimed) or send a copy.
    #[serde(default)]
    pub mode: TransferMode,
    /// Sites whose data is left out (their sign-ins will most likely be lost).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub exclude_sites: Vec<String>,
}

/// Optional parts of a transfer file; site data, the model, the seed and the state always travel.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ExportInclude {
    /// History and bookmarks.
    #[serde(default = "on")]
    pub history: bool,
    /// Saved passwords and autofill.
    #[serde(default = "on")]
    pub passwords: bool,
    /// The proxy with its password.
    #[serde(default = "on")]
    pub proxy: bool,
    /// Extensions and their data (enabled at import only after confirmation).
    #[serde(default = "on")]
    pub extensions: bool,
    /// HTTP, code and GPU caches ("exact copy"; the file gets much larger).
    #[serde(default)]
    pub caches: bool,
}

impl Default for ExportInclude {
    fn default() -> Self {
        Self {
            history: true,
            passwords: true,
            proxy: true,
            extensions: true,
            caches: false,
        }
    }
}

fn on() -> bool {
    true
}

/// How a transfer file is encrypted.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[serde(rename_all = "snake_case")]
pub enum Protection {
    /// For these recipients only: their recipient codes.
    Recipients(#[schemars(length(min = 1, max = 32))] Vec<RecipientCode>),
    /// With a password passed on by another channel.
    Password(#[schemars(length(min = 12, max = 1024))] String),
}

/// Hand over or copy.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum TransferMode {
    /// The sender's profile is marked as handed over and does not start until reclaimed.
    #[default]
    Move,
    /// The sender keeps a working copy (both copies may then be used from two places).
    Copy,
}

/// Result of `profiles.export`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ExportResult {
    /// The written file.
    pub path: FilePath,
    /// Its size.
    pub size_bytes: u64,
    /// SHA-256 of the file, hex.
    pub sha256: String,
    /// Profiles in the file.
    pub profiles: u32,
}
