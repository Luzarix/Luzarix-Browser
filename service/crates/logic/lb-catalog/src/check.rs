//! What every record must satisfy: a valid id, version from 1, a dated origin, unique (id, version) per kind,
//! font includes that exist and do not loop, and non-empty, unique values.

use std::collections::{BTreeMap, BTreeSet};

use crate::load::CatalogError;
use crate::records::Record;
use crate::records::cards::{Chip, GpuCardsRecord};
use crate::records::fonts::FontSetRecord;
use crate::records::gpu::GpuSetRecord;
use crate::records::hardware::HardwareStatsRecord;
use crate::records::screens::{BuiltInPanels, ScreenSetRecord};

/// The kinds of computers a card is built into.
const CLASSES: [&str; 2] = ["desktop", "laptop"];

fn error(place: String, problem: impl Into<String>) -> CatalogError {
    CatalogError {
        place,
        problem: problem.into(),
    }
}

fn valid_date(text: &str) -> bool {
    let parts: Vec<&str> = text.split('-').collect();
    parts.len() == 3
        && parts
            .iter()
            .zip([4, 2, 2])
            .all(|(p, n)| p.len() == n && p.bytes().all(|b| b.is_ascii_digit()))
}

fn valid_id(id: &str) -> bool {
    let parts: Vec<&str> = id.split('/').collect();
    let part_ok = |p: &&str| {
        !p.is_empty()
            && p.len() <= 64
            && p.bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"._-".contains(&b))
    };
    (1..=4).contains(&parts.len())
        && parts.iter().all(part_ok)
        && id.as_bytes()[0].is_ascii_lowercase() | id.as_bytes()[0].is_ascii_digit()
}

/// Checks the common part of records of one kind.
pub fn records<R: Record>(kind: &str, records: &[R]) -> Result<(), CatalogError> {
    let mut seen = BTreeSet::new();
    for record in records {
        let place = format!("{kind}/{}@{}", record.id().0, record.version());
        if !valid_id(&record.id().0) {
            return Err(error(place, "the id is not a set id"));
        }
        if record.version() == 0 {
            return Err(error(place, "versions start at 1"));
        }
        let source = record.source();
        if source.reference.trim().is_empty() || !valid_date(&source.collected_at) {
            return Err(error(
                place,
                "the origin needs a reference and a YYYY-MM-DD date",
            ));
        }
        if !seen.insert((record.id().0.clone(), record.version())) {
            return Err(error(place, "listed twice"));
        }
    }
    Ok(())
}

/// Every name of a list non-empty, single-line and unique.
pub fn names(place: &str, names: &[String]) -> Result<(), CatalogError> {
    let mut seen = BTreeSet::new();
    for name in names {
        if name.trim().is_empty() || name.len() > 128 || name.chars().any(char::is_control) {
            return Err(error(place.to_string(), format!("bad name {name:?}")));
        }
        if !seen.insert(name) {
            return Err(error(place.to_string(), format!("{name:?} listed twice")));
        }
    }
    Ok(())
}

/// A GPU set: extensions and features are names, vendor and renderer single lines.
pub fn gpu_set(set: &GpuSetRecord) -> Result<(), CatalogError> {
    let place = format!("gpu_sets/{}", set.id.0);
    names(&place, &set.webgl.extensions)?;
    names(&place, &set.webgl2.extensions)?;
    if let Some(webgpu) = &set.webgpu {
        names(&place, &webgpu.features)?;
    }
    names(
        &place,
        &[set.unmasked_vendor.clone(), set.unmasked_renderer.clone()],
    )?;
    if set.classes.is_empty() || !set.classes.iter().all(|c| CLASSES.contains(&c.as_str())) {
        return Err(error(place, format!("bad classes {:?}", set.classes)));
    }
    Ok(())
}

/// Font sets: names, and includes that exist (same OS version) without loops.
pub fn font_sets(sets: &[FontSetRecord]) -> Result<(), CatalogError> {
    let by_id: BTreeMap<&str, &FontSetRecord> = sets.iter().map(|s| (s.id.0.as_str(), s)).collect();
    for set in sets {
        let place = format!("font_sets/{}", set.id.0);
        names(&place, &set.families)?;
        for include in &set.includes {
            let Some(target) = by_id.get(include.0.as_str()) else {
                return Err(error(
                    place,
                    format!("includes the unknown set {}", include.0),
                ));
            };
            if target.os != set.os || target.os_version != set.os_version {
                return Err(error(
                    place,
                    format!("includes {} of another OS version", include.0),
                ));
            }
            if !target.includes.is_empty() {
                return Err(error(
                    place,
                    format!(
                        "includes {}, which includes others (one level only)",
                        include.0
                    ),
                ));
            }
        }
        if set.families.is_empty() && set.includes.is_empty() {
            return Err(error(place, "an empty set"));
        }
    }
    Ok(())
}

/// The computers of a family of cards: each kind once, with its facts and their source, and laptops wherever there are
/// cards of laptops: nobody puts those cards into another computer, so what was sold is all there is.
fn sold_in(place: &str, family: &GpuCardsRecord) -> Result<(), CatalogError> {
    let mut seen = BTreeSet::new();
    for sold in &family.sold_in {
        let least = sold.least_cores > 0 && sold.least_memory_gb > 0;
        let facts = least && !sold.reference.trim().is_empty();
        if !facts || !CLASSES.contains(&sold.class.as_str()) || !seen.insert(sold.class.as_str()) {
            return Err(error(
                place.to_string(),
                format!("bad computers {:?}", sold.class),
            ));
        }
    }
    let laptops = family.cards.iter().any(|card| card.class == "laptop");
    if laptops && !seen.contains("laptop") {
        return Err(error(place.to_string(), "nothing is known of its laptops"));
    }
    Ok(())
}

/// Cards: a name with a device number of four digits and a class, once each; memory, speed and share known.
pub fn cards(families: &[GpuCardsRecord]) -> Result<(), CatalogError> {
    for family in families {
        let place = format!("gpu_cards/{}", family.id.0);
        sold_in(&place, family)?;
        let mut seen = BTreeSet::new();
        for card in &family.cards {
            let digits = card.device_id.strip_prefix("0x").unwrap_or_default();
            if digits.len() != 4 || u16::from_str_radix(digits, 16).is_err() {
                return Err(error(place, format!("bad number {:?}", card.device_id)));
            }
            if !CLASSES.contains(&card.class.as_str()) {
                return Err(error(place, format!("unknown class {:?}", card.class)));
            }
            if card.vram_mb == 0 || card.speed == 0 || !(0.0..=1.0).contains(&card.share) {
                return Err(error(place, format!("{}: a value is missing", card.name)));
            }
            let empty = |c: &Chip| c.cores.iter().min().is_none_or(|n| *n == 0);
            let bad = |c: &Chip| empty(c) || c.least_memory_gb == 0;
            if card.chip.as_ref().is_some_and(bad) {
                return Err(error(place, format!("{}: bad processors", card.name)));
            }
            if !seen.insert((&card.name, &card.device_id)) {
                return Err(error(place, format!("{} listed twice", card.name)));
            }
        }
    }
    Ok(())
}

fn sums_to_one(place: String, shares: impl Iterator<Item = f64>) -> Result<(), CatalogError> {
    let mut total = 0.0;
    for share in shares {
        if !(0.0..=1.0).contains(&share) {
            return Err(error(place, "a share outside 0–1"));
        }
        total += share;
    }
    if (total - 1.0).abs() > 0.01 {
        return Err(error(place, format!("shares add up to {total:.3}, not 1")));
    }
    Ok(())
}

/// Shares of every distribution add up to 1.
pub fn shares(
    screens: &[ScreenSetRecord],
    hardware: &[HardwareStatsRecord],
) -> Result<(), CatalogError> {
    for set in screens {
        sums_to_one(
            format!("screens/{}", set.id.0),
            set.screens.iter().map(|s| s.share),
        )?;
        let known = |panels: &BuiltInPanels| {
            !panels.sizes.is_empty() && !panels.reference.trim().is_empty()
        };
        if !set.built_in.as_ref().is_none_or(known) {
            let place = format!("screens/{}/built_in", set.id.0);
            return Err(error(place, "no sizes or no source"));
        }
    }
    for stats in hardware {
        let place = |what: &str| format!("hardware/{}/{what}", stats.id.0);
        sums_to_one(place("cores"), stats.cores.iter().map(|s| s.share))?;
        let parts = stats.cores.iter().filter_map(|s| s.desktops);
        if !parts.into_iter().all(|part| (0.0..=1.0).contains(&part)) {
            return Err(error(place("cores"), "a part of desktops outside 0–1"));
        }
        sums_to_one(
            place("device_memory"),
            stats.device_memory.iter().map(|s| s.share),
        )?;
        sums_to_one(
            place("gpu_renderers"),
            stats.gpu_renderers.iter().map(|s| s.share),
        )?;
    }
    Ok(())
}
