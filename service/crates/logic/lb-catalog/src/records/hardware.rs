//! Hardware statistics: how often Chrome on an OS reports each core count, memory size and GPU.

use lb_profile_schema::catalog_ref::SetId;
use lb_profile_schema::device::os::OsName;
use serde::{Deserialize, Serialize};

use super::{Source, record};

/// A value with its share, 0–1.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Share<T> {
    /// The value.
    pub value: T,
    /// Its share.
    pub share: f64,
}

/// A number of logical processors with its share.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CoreShare {
    /// The number.
    pub value: u16,
    /// Its share, 0–1.
    pub share: f64,
    /// The part of the computers with that number that are desktops, as the makers' lists of processors have it; absent
    /// where nothing is known.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub desktops: Option<f64>,
}

/// A GPU as WebGL names it, with its share.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RendererShare {
    /// `UNMASKED_VENDOR_WEBGL`.
    pub vendor: String,
    /// `UNMASKED_RENDERER_WEBGL`.
    pub renderer: String,
    /// Its share.
    pub share: f64,
}

/// Hardware statistics of one OS.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HardwareStatsRecord {
    /// Id (`windows/chrome`).
    pub id: SetId,
    /// Version of its values.
    pub version: u32,
    /// Origin.
    pub source: Source,
    /// OS.
    pub os: OsName,
    /// `navigator.hardwareConcurrency`.
    pub cores: Vec<CoreShare>,
    /// `navigator.deviceMemory` (GB, as Chrome rounds it).
    pub device_memory: Vec<Share<f64>>,
    /// GPUs.
    pub gpu_renderers: Vec<RendererShare>,
}
record!(HardwareStatsRecord);
