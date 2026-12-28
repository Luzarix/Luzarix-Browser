//! The signed release manifest of an engine build.

use lb_control::digest::Sha256Hex;
use lb_profile_schema::device::os::{CpuArch, OsName};
use lb_profile_schema::{EngineVersion, Timestamp};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::signature::Signature;

/// The manifest of one engine release.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct EngineManifest {
    /// Always `"lbe/1"`.
    pub format: EngineManifestFormat,
    /// Chromium version of the build.
    pub version: EngineVersion,
    /// Luzarix build number for this Chromium version (`158.0.8127.107-lb2` is build 2).
    #[schemars(range(min = 1))]
    pub build: u32,
    /// Release time.
    pub released_at: Timestamp,
    /// How fast it reaches the profiles of a computer.
    #[serde(default)]
    pub pace: ReleasePace,
    /// Oldest service version that may install it (semver).
    pub min_service: String,
    /// Files of the release.
    #[schemars(length(min = 1))]
    pub assets: Vec<EngineAsset>,
    /// Signature of the release key.
    pub signature: Signature,
}

/// How fast a release reaches the profiles of a computer: a few of them first, chosen by their ids, and more every day.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum ReleasePace {
    /// All profiles after 7 days: the comparison with the Chrome of the same version found something that was answered.
    #[default]
    Careful,
    /// All profiles after 2 days: the comparison found nothing.
    Quick,
}

/// `updates.json`, the one document an installed program asks for newer versions. Its other members belong to the update
/// of the program itself (Tauri's static format).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct ReleaseUpdates {
    /// The engine releases.
    pub engine: EngineReleases,
}

/// The engine releases a service may choose from. The list is not signed: every manifest carries its own signature.
/// Members a service does not know are passed over: installed services read lists that are written years later.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct EngineReleases {
    /// Always `"lbe/1"`.
    pub format: EngineManifestFormat,
    /// The signed manifests, newest first by convention (the service sorts them itself). They stay as they came until
    /// their signature is checked: one that is not valid does not spoil the others.
    #[schemars(with = "Vec<EngineManifest>")]
    pub manifests: Vec<Value>,
    /// Releases that were taken back: no profile moves to them any more, installed or not. A release that is no longer
    /// named here counts again.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub withdrawn: Vec<WithdrawnRelease>,
}

/// A release that was taken back.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct WithdrawnRelease {
    /// Its Chromium version.
    pub version: EngineVersion,
    /// Its Luzarix build number.
    #[schemars(range(min = 1))]
    pub build: u32,
    /// Why, in one English sentence for the user.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
}

/// Format tag of an engine manifest.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, JsonSchema)]
pub enum EngineManifestFormat {
    /// `lbe/1`.
    #[default]
    #[serde(rename = "lbe/1")]
    Lbe1,
}

/// One file of an engine release.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct EngineAsset {
    /// File name (`luzarix-browser-engine-158.0.8127.107-lb1-windows-x86_64.zip`).
    pub name: String,
    /// What it is.
    pub kind: AssetKind,
    /// OS.
    pub os: OsName,
    /// Architecture.
    pub arch: CpuArch,
    /// Size in bytes.
    pub size: u64,
    /// SHA-256.
    pub sha256: Sha256Hex,
    /// Download URL.
    pub url: String,
}

/// Kind of release file.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum AssetKind {
    /// The engine itself (a zip the service unpacks into `engines/<version>/`).
    Engine,
    /// Debug symbols for crash dumps.
    Symbols,
    /// The profile file map of the engine: a file of the first release only, since then a part of the service.
    FileMap,
}
