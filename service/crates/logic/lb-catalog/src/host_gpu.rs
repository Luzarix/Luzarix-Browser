//! Whether a GPU set fits the display adapters of this computer: a page sees the real GPU's rendering and compute
//! output, how fast it is and how much it can allocate, so the claimed GPU is of its vendor and not larger.

use crate::collected::gpu_vendor;
use crate::records::gpu::GpuSetRecord;

/// Dedicated memory up to this size (MiB) says little: integrated GPUs take what they need from the system's memory.
const SHARED_MEMORY_MB: u32 = 1024;

/// A display adapter as the OS names it, with its dedicated video memory (MiB) where the driver says it.
pub type Adapter<'a> = (&'a str, Option<u32>);

fn real<'a>(adapters: &[Adapter<'a>]) -> Vec<(String, Option<u32>)> {
    adapters
        .iter()
        .map(|(name, memory)| (gpu_vendor(name), *memory))
        .filter(|(vendor, _)| vendor != "microsoft")
        .collect()
}

/// The set is of a vendor of a real adapter; any set when no real adapter is known.
pub fn vendor_fits(set: &GpuSetRecord, adapters: &[Adapter<'_>]) -> bool {
    let real = real(adapters);
    let claimed = gpu_vendor(&set.unmasked_renderer);
    real.is_empty() || real.iter().any(|(vendor, _)| *vendor == claimed)
}

/// The set has no more video memory than an adapter of its vendor. What is not known fits.
pub fn memory_fits(set: &GpuSetRecord, adapters: &[Adapter<'_>]) -> bool {
    let Some(claimed) = set.vram_mb.filter(|mb| *mb > SHARED_MEMORY_MB) else {
        return true;
    };
    let vendor = gpu_vendor(&set.unmasked_renderer);
    let same: Vec<Option<u32>> = real(adapters)
        .into_iter()
        .filter(|(name, _)| *name == vendor)
        .map(|(_, memory)| memory)
        .collect();
    same.is_empty()
        || same
            .iter()
            .any(|memory| memory.is_none_or(|mb| claimed <= mb))
}
