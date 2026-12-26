//! GPU sets: everything a page reads of a GPU through WebGL and WebGPU on one OS and ANGLE backend.

use std::collections::BTreeMap;

use lb_profile_schema::catalog_ref::{CatalogRef, SetId};
use lb_profile_schema::device::os::OsName;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::{Source, record};

/// The WebGL view of a GPU (one context version).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WebGlView {
    /// `getParameter` results by parameter name (`MAX_TEXTURE_SIZE`, `ALIASED_LINE_WIDTH_RANGE`, …).
    pub parameters: BTreeMap<String, Value>,
    /// `getSupportedExtensions()`, in order.
    pub extensions: Vec<String>,
    /// `getShaderPrecisionFormat` as `[rangeMin, rangeMax, precision]` by `SHADER/PRECISION` (`VERTEX/HIGH_FLOAT`).
    pub shader_precision: BTreeMap<String, [i32; 3]>,
}

/// The WebGPU view of a GPU.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WebGpuView {
    /// `GPUAdapterInfo.vendor`.
    pub vendor: String,
    /// `GPUAdapterInfo.architecture`.
    pub architecture: String,
    /// `GPUAdapterInfo.device`.
    #[serde(default)]
    pub device: String,
    /// `GPUAdapterInfo.description`.
    #[serde(default)]
    pub description: String,
    /// Adapter features.
    pub features: Vec<String>,
    /// Adapter limits.
    pub limits: BTreeMap<String, u64>,
}

/// A GPU set.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GpuSetRecord {
    /// Id (`nvidia-rtx-3060-d3d11-win11`).
    pub id: SetId,
    /// Version of its values.
    pub version: u32,
    /// Origin.
    pub source: Source,
    /// Chrome's major versions that gave these values on the card.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub read_with: Vec<String>,
    /// OS.
    pub os: OsName,
    /// ANGLE backend (`d3d11`, `metal`).
    pub backend: String,
    /// Device class it is plausible for (`desktop`, `laptop`).
    pub classes: Vec<String>,
    /// `UNMASKED_VENDOR_WEBGL`.
    pub unmasked_vendor: String,
    /// `UNMASKED_RENDERER_WEBGL` (the ANGLE string of the OS).
    pub unmasked_renderer: String,
    /// Dedicated video memory of the GPU in MiB, as DXGI reports it (`DXGI_ADAPTER_DESC.DedicatedVideoMemory`).
    /// The engine decides Chrome's built-in AI by it (above 4 GiB: the GPU path). Absent when it was not collected.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub vram_mb: Option<u32>,
    /// WebGL 1.
    pub webgl: WebGlView,
    /// WebGL 2.
    pub webgl2: WebGlView,
    /// WebGPU, when the browser exposes it on that system.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub webgpu: Option<WebGpuView>,
}
record!(GpuSetRecord);

impl GpuSetRecord {
    /// How a device model names the set.
    pub fn reference(&self) -> CatalogRef {
        CatalogRef {
            set: self.id.clone(),
            version: self.version,
        }
    }
}
