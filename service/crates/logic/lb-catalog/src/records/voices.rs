//! Voice sets: what `speechSynthesis.getVoices()` lists on an OS and language.

use lb_profile_schema::catalog_ref::SetId;
use lb_profile_schema::device::os::OsName;
use serde::{Deserialize, Serialize};

use super::{Source, record};

/// One voice.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Voice {
    /// `name`.
    pub name: String,
    /// `lang` (BCP 47).
    pub lang: String,
    /// `localService`.
    pub local_service: bool,
    /// `default`.
    pub default: bool,
}

/// A voice set.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct VoiceSetRecord {
    /// Id (`windows-11/en-US`).
    pub id: SetId,
    /// Version of its values.
    pub version: u32,
    /// Origin.
    pub source: Source,
    /// OS.
    pub os: OsName,
    /// The voices, in `getVoices()` order.
    pub voices: Vec<Voice>,
}
record!(VoiceSetRecord);
