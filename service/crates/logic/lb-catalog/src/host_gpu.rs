//! Whether a GPU set fits the display adapters of this computer: a page sees the real GPU's rendering and compute
//! output, how fast it is and how much it can allocate, so the claimed GPU is of its vendor and architecture, not
//! noticeably faster and not larger (ADR 0015).

use crate::Catalog;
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

/// Whether pages of this computer come out as with the set's card. Once the computer's own card was read (`own`), its
/// set answers: the card itself, or one of its architecture, at most a little faster.
/// Before that the names of the adapters have to do, and what they do not tell fits.
pub fn draws_like(set: &GpuSetRecord, catalog: &Catalog, adapters: &[Adapter<'_>]) -> bool {
    let families = &catalog.gpu_cards;
    let Some(own) = catalog.own_gpu() else {
        return vendor_fits(set, adapters) && family_fits(set, adapters, families);
    };
    if set.unmasked_renderer == own.unmasked_renderer {
        return true;
    }
    let (Some((real, card)), Some((claimed, other))) = (
        family::card_of(families, own),
        family::card_of(families, set),
    ) else {
        return false;
    };
    real.id == claimed.id && not_faster(other.speed, card.speed)
}

fn not_faster(claimed: u32, real: u32) -> bool {
    claimed * 100 <= real * (100 + FASTER_PERCENT)
}

fn real<'a>(adapters: &[Adapter<'a>]) -> Vec<(String, Option<u32>)> {
    adapters
        .iter()
        .map(|(name, memory)| (gpu_vendor(name), *memory))
        .filter(|(vendor, _)| vendor != "microsoft")
        .collect()
}

/// Whether the OS names adapters and none is a card, as on many rented servers: software draws the pages there, and no
/// card looks like it.
pub fn no_card(adapters: &[Adapter<'_>]) -> bool {
    !adapters.is_empty() && real(adapters).is_empty()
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
            let known = family::named(families, name);
            let mut like_it = known.iter().filter(|(real, _)| real.id == claimed.id);
            *name == card.name
                || known.is_empty()
                || like_it.any(|(_, speed)| not_faster(card.speed, *speed))
        })
}
