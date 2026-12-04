//! Font sets: family names (never font files) of an OS version, its language packs, and sets per display language
//! that include them.

use lb_profile_schema::catalog_ref::SetId;
use lb_profile_schema::device::os::OsName;
use serde::{Deserialize, Serialize};

use super::{Source, record};

/// A font set.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FontSetRecord {
    /// Id (`windows-11/base`, `windows-11/pack/japanese`, `windows-11/ja-JP`).
    pub id: SetId,
    /// Version of its values.
    pub version: u32,
    /// Origin.
    pub source: Source,
    /// OS.
    pub os: OsName,
    /// OS version (`10`, `11`, `15`).
    pub os_version: String,
    /// Display languages the set is meant for.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub languages: Vec<String>,
    /// Other font sets (same kind, version 1 of the same OS version) whose families this one includes.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub includes: Vec<SetId>,
    /// Family names of its own.
    #[serde(default)]
    pub families: Vec<String>,
}
record!(FontSetRecord);
