//! The graphics cards of one GPU architecture: what tells one from another. Everything else a page reads of them — WebGL
//! and WebGPU parameters, how pictures come out — is the architecture's.

use lb_profile_schema::catalog_ref::SetId;
use serde::{Deserialize, Serialize};

use super::{Source, record};

/// The processors a card is a part of, over all of them that were sold.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Chip {
    /// Their logical processors.
    pub cores: Vec<u16>,
    /// The memory of the smallest computer with one, in GB.
    pub least_memory_gb: u16,
}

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
    /// The processors it is a part of; absent for a card of its own.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chip: Option<Chip>,
}

/// What is known of the computers of one kind that were sold with the cards of a record. A kind that is not listed can
/// have anything.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SoldIn {
    /// The kind of computer (`desktop`, `laptop`).
    pub class: String,
    /// The logical processors of the weakest one.
    pub least_cores: u16,
    /// The memory of the smallest one, in GB.
    pub least_memory_gb: u16,
    /// Sizes in physical pixels, width and height, that none of them had as its screen.
    pub no_screens: Vec<[u32; 2]>,
    /// Where this is known from.
    pub reference: String,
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
    /// The computers they were sold in.
    pub sold_in: Vec<SoldIn>,
    /// The cards.
    pub cards: Vec<GpuCard>,
}
record!(GpuCardsRecord);
