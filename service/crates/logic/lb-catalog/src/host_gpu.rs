//! Whether a GPU set fits the display adapters of this computer: a page sees the real GPU's rendering and compute
//! output, how fast it is and how much it can allocate, so the claimed GPU is of its vendor and architecture, not
//! noticeably faster and not larger (ADR 0015).

use crate::collected::gpu_vendor;
use crate::family;
use crate::records::cards::GpuCardsRecord;
use crate::records::gpu::GpuSetRecord;

/// Dedicated memory up to this size (MiB) says little: integrated GPUs take what they need from the system's memory.
const SHARED_MEMORY_MB: u32 = 1024;

/// How much faster than the real card a claimed one may be, percent. Cards of one name differ by as much: factory
/// clocks, coolers and power limits of laptops.
const FASTER_PERCENT: u32 = 20;

/// Cards of one size report a little more or less memory; the part that is not noticed, percent.
const MEMORY_PERCENT: u32 = 5;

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
            .any(|memory| memory.is_none_or(|mb| claimed <= mb + mb * MEMORY_PERCENT / 100))
}

/// The set's card draws as an adapter does: of its architecture and at most a little faster. What is not known fits.
pub fn family_fits(
    set: &GpuSetRecord,
    adapters: &[Adapter<'_>],
    families: &[GpuCardsRecord],
) -> bool {
    let Some((claimed, card)) = family::card_of(families, set) else {
        return true;
    };
    let same_vendor: Vec<&str> = adapters
        .iter()
        .map(|(name, _)| *name)
        .filter(|name| gpu_vendor(name) == claimed.vendor)
        .collect();
    same_vendor.is_empty()
        || same_vendor.iter().any(|name| {
            *name == card.name
                || family::named(families, name).is_none_or(|(real, speed)| {
                    real.id == claimed.id && card.speed * 100 <= speed * (100 + FASTER_PERCENT)
                })
        })
}
