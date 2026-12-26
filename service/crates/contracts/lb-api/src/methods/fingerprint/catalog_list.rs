//! `fingerprint.catalog.list`.

use lb_profile_schema::CatalogRef;
use lb_profile_schema::device::keyboard::KeyboardLayout;
use lb_profile_schema::device::os::OsName;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::generate::DeviceClass;

lb_rpc::method!(
    /// Sets of the device catalogue (GPU, fonts, voices), newest version of each, its keyboards, and the kinds of
    /// computers a fingerprint can be of here.
    FingerprintCatalogList, "fingerprint.catalog.list", CatalogListParams => CatalogList
);

/// Params of `fingerprint.catalog.list`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[derive(Default)]
pub struct CatalogListParams {
    /// Only sets of this kind.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kind: Option<CatalogKind>,
    /// Only sets of this OS.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub os: Option<OsName>,
}

/// Kind of catalogue set.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
#[allow(missing_docs)]
pub enum CatalogKind {
    Gpu,
    Fonts,
    Voices,
}

/// Result of `fingerprint.catalog.list`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct CatalogList {
    /// The sets.
    pub sets: Vec<CatalogSet>,
    /// The keyboards `device.keyboard` may name, in alphabetical order; empty when `kind` asks for sets only.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub keyboards: Vec<KeyboardLayout>,
    /// What `class` of `fingerprint.generate` can be on this computer, for the asked OS or else the computer's own: no
    /// laptop was sold with some graphics cards and few processors. Empty when `kind` asks for sets only.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub classes: Vec<DeviceClass>,
}

/// A catalogue set.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct CatalogSet {
    /// Kind.
    pub kind: CatalogKind,
    /// Reference to pin in a profile.
    pub set: CatalogRef,
    /// OS it belongs to.
    pub os: OsName,
    /// Human-readable title (`NVIDIA GeForce RTX 3060, Direct3D 11`).
    pub title: String,
    /// Where the values come from and when they were recorded.
    pub provenance: String,
}
