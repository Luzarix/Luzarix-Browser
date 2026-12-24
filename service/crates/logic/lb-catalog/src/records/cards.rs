//! The graphics cards of one GPU architecture: what tells one from another. Everything else a page reads of them — WebGL
//! and WebGPU parameters, how pictures come out — is the architecture's.

use lb_profile_schema::catalog_ref::SetId;
use serde::{Deserialize, Serialize};

use super::{Source, record};

/// One card.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GpuCard {
    /// Its name as the driver gives it (`NVIDIA GeForce GTX 1660`).
    pub name: String,
    /// Its PCI device number (`0x2184`).
    pub device_id: String,
    /// The kind of computer it is built into (`desktop`, `laptop`).
    pub class: String,
    /// Dedicated video memory in MiB, as DXGI reports it.
    pub vram_mb: u32,
    /// How fast it draws compared with the other cards of the record.
    pub speed: u32,
    /// The part of Chrome's users on Windows who have it.
    pub share: f64,
}

/// The cards of an architecture.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GpuCardsRecord {
    /// Id (`nvidia/turing`).
    pub id: SetId,
    /// Version of its values.
    pub version: u32,
    /// Origin.
    pub source: Source,
    /// Vendor (`nvidia`), as `gpu_vendor` gives it.
    pub vendor: String,
    /// `GPUAdapterInfo.architecture` (`turing`).
    pub architecture: String,
    /// The cards.
    pub cards: Vec<GpuCard>,
}
record!(GpuCardsRecord);
