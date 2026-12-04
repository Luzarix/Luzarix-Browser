//! Codec sets: what media queries answer on an OS and GPU class.

use std::collections::BTreeMap;

use lb_profile_schema::catalog_ref::SetId;
use lb_profile_schema::device::os::OsName;
use serde::{Deserialize, Serialize};

use super::{Source, record};

/// A codec set.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CodecSetRecord {
    /// Id (`windows-11/nvidia`).
    pub id: SetId,
    /// Version of its values.
    pub version: u32,
    /// Origin.
    pub source: Source,
    /// OS.
    pub os: OsName,
    /// `canPlayType` answers (`""`, `"maybe"`, `"probably"`) by MIME type with codecs.
    pub can_play_type: BTreeMap<String, String>,
    /// `MediaSource.isTypeSupported` by MIME type with codecs.
    pub media_source: BTreeMap<String, bool>,
}
record!(CodecSetRecord);
