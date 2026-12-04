//! The manifest of a transfer file (`manifest.json`, the first entry of the archive).

use std::collections::BTreeMap;

use lb_api::methods::profiles::export::{ExportInclude, TransferMode};
use lb_control::digest::{ContinuityDigest, Sha256Hex};
use lb_profile_schema::profile::ProfileName;
use lb_profile_schema::{EngineVersion, ProfileId, Timestamp};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::file_map::{FileClass, TransferPart};
use crate::signature::Signature;

/// `manifest.json` of a `.lbprofile` file.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct TransferManifest {
    /// Always `"lbx/1"`.
    pub format: TransferFormat,
    /// When the file was written.
    pub created_at: Timestamp,
    /// Hand-over or copy.
    pub mode: TransferMode,
    /// Optional parts that were included.
    pub include: ExportInclude,
    /// Who wrote it.
    pub sender: TransferSender,
    /// The oldest engine that may run the profiles: the highest engine any of them has used.
    pub min_engine: EngineVersion,
    /// The profiles.
    #[schemars(length(min = 1, max = 1000))]
    pub profiles: Vec<ManifestProfile>,
    /// Every other entry of the archive, in archive order.
    pub contents: Vec<ContentEntry>,
    /// Continuity digest of each profile, taken at export.
    pub digests: BTreeMap<ProfileId, ContinuityDigest>,
    /// The sender's signature of this manifest.
    pub signature: Signature,
}

/// Format tag of a transfer file.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, JsonSchema)]
pub enum TransferFormat {
    /// `lbx/1`.
    #[default]
    #[serde(rename = "lbx/1")]
    Lbx1,
}

/// The sender of a transfer file.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct TransferSender {
    /// Name the sender chose to show, when any.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(length(max = 128))]
    pub name: Option<String>,
    /// Version of the service that wrote the file.
    pub service: String,
}

/// One profile of a transfer file.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ManifestProfile {
    /// Id.
    pub id: ProfileId,
    /// Name.
    pub name: ProfileName,
    /// Revision of its `profile.json`.
    pub revision: u64,
    /// The highest engine version that ran it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub highest_engine: Option<EngineVersion>,
}

/// One entry of the archive besides the manifest.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ContentEntry {
    /// Path inside the archive (`profiles/<id>/data/Network/Cookies`): relative, `/`-separated, no `..`.
    #[schemars(regex(pattern = r#"^profiles/[0-9a-f-]{36}/[^\\:*?"<>|]+$"#))]
    pub path: String,
    /// Size in bytes.
    pub size: u64,
    /// SHA-256 of the entry's bytes.
    pub sha256: Sha256Hex,
    /// Class of the file in the file map (`data`, or `cache` in an exact copy).
    pub class: FileClass,
    /// Part it belongs to (the user may leave optional parts out).
    pub part: TransferPart,
    /// Site the data belongs to, when the file map knows it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub site: Option<String>,
}
