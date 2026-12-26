//! Cards of one architecture (ADR 0015). A page sees the real card draw: only a card of the same architecture draws and
//! computes the same, so a set recorded on one card holds for its sisters, which differ in name, device number, memory
//! and speed.

use crate::names::{gpu_name, id_name};
use crate::records::cards::{GpuCard, GpuCardsRecord, SoldIn};
use crate::records::gpu::GpuSetRecord;
use crate::records::{Origin, Source};

/// The device number in an ANGLE renderer string: `… GTX 1660 (0x00002184) Direct3D11 …` → 0x2184.
fn device_number(renderer: &str) -> Option<u32> {
    let (_, rest) = renderer.split_once(" (0x")?;
    u32::from_str_radix(rest.split_once(')')?.0, 16).ok()
}

fn number(card: &GpuCard) -> Option<u32> {
    u32::from_str_radix(card.device_id.strip_prefix("0x")?, 16).ok()
}

/// The card a set stands for, with the record of its architecture.
pub fn card_of<'a>(
    families: &'a [GpuCardsRecord],
    set: &GpuSetRecord,
) -> Option<(&'a GpuCardsRecord, &'a GpuCard)> {
    let name = gpu_name(&set.unmasked_renderer);
    let wanted = device_number(&set.unmasked_renderer);
    families.iter().find_map(|family| {
        let card = family
            .cards
            .iter()
            .find(|card| card.name == name && number(card) == wanted)?;
        Some((family, card))
    })
}

/// What is known of the computers that were sold with the set's card; of graphics in a processor, those with its
/// processors.
pub fn sold_in(families: &[GpuCardsRecord], set: &GpuSetRecord) -> Option<SoldIn> {
    let (family, card) = card_of(families, set)?;
    let mut computers = family.sold_in.iter();
    let mut sold = computers.find(|sold| sold.class == card.class)?.clone();
    if let Some(chip) = &card.chip {
        sold.least_cores = chip.cores.iter().copied().min().unwrap_or_default();
        sold.least_memory_gb = chip.least_memory_gb;
    }
    Some(sold)
}

/// The architectures with a card the OS names so, each with the speed of the slowest one: `Intel(R) UHD Graphics` are
/// chips of three generations.
pub fn named<'a>(families: &'a [GpuCardsRecord], name: &str) -> Vec<(&'a GpuCardsRecord, u32)> {
    let slowest = |family: &'a GpuCardsRecord| {
        let same = family.cards.iter().filter(|card| card.name == name);
        Some((family, same.map(|card| card.speed).min()?))
    };
    families.iter().filter_map(slowest).collect()
}

fn sister(recorded: &GpuSetRecord, family: &GpuCardsRecord, card: &GpuCard) -> GpuSetRecord {
    let name = gpu_name(&recorded.unmasked_renderer);
    let id = &recorded.id.0;
    let (prefix, suffix) = id.split_once(&id_name(&name)).unwrap_or(("", ""));
    let digits = card.device_id.trim_start_matches("0x");
    let own = device_number(&recorded.unmasked_renderer).unwrap_or_default();
    let mut set = recorded.clone();
    set.id.0 = format!(
        "{prefix}{}-{}{suffix}",
        id_name(&card.name),
        digits.to_lowercase()
    );
    set.source = Source {
        origin: Origin::Derived,
        reference: format!(
            "the values of {} (the same architecture, {}); the card: {}",
            recorded.id.0, family.architecture, family.id.0
        ),
        collected_at: family.source.collected_at.clone(),
    };
    set.classes = vec![card.class.clone()];
    set.unmasked_renderer = recorded.unmasked_renderer.replace(
        &format!("{name} (0x{own:08X})"),
        &format!("{} (0x{digits:0>8})", card.name),
    );
    set.vram_mb = Some(card.vram_mb);
    set
}

/// The sets of the other cards of every recorded set's architecture (a derived one has its sisters already).
pub fn sisters(sets: &[GpuSetRecord], families: &[GpuCardsRecord]) -> Vec<GpuSetRecord> {
    let mut made = Vec::new();
    let alone = [Origin::Test, Origin::Derived, Origin::Carried];
    let recorded = |set: &&GpuSetRecord| !alone.contains(&set.source.origin);
    for recorded in sets.iter().filter(recorded) {
        let Some((family, own)) = card_of(families, recorded) else {
            continue;
        };
        for card in family.cards.iter().filter(|card| *card != own) {
            made.push(sister(recorded, family, card));
        }
    }
    made
}
