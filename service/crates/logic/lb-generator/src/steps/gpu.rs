//! The GPU set: one of the catalogue's sets for the OS and device class, weighted by how often real Chrome devices
//! of that OS report its renderer. With the host known, only sets of the host GPU's vendor: the page sees the real
//! GPU's rendering and compute output, so the claimed one must be of its family (register row 34) — and, where the
//! catalogue has such a set, of its architecture, not faster and with no more video memory (ADR 0015). A card of laptops
//! comes only with as many logical processors as the weakest laptop with it had: where the profile may not claim so many,
//! another card or form is drawn. The set the service read of the computer's own card (ADR 0017) goes before all that:
//! then it and the cards of its architecture are the choice, and what is known of the computers sold with a card gives way
//! to the computer at hand.

use lb_api::methods::fingerprint::generate::DeviceClass;
use lb_catalog::Catalog;
use lb_catalog::chip::AtHand;
use lb_catalog::family;
use lb_catalog::host_gpu::{draws_like, memory_fits, vendor_fits};
use lb_catalog::reading::same_limits;
use lb_catalog::records::Origin;
use lb_catalog::records::cards::SoldIn;
use lb_catalog::records::gpu::GpuSetRecord;
use lb_platform::host::HostFacts;
use lb_profile_schema::device::os::OsName;

use crate::error::{GenerateError, GenerateResult};
use crate::random::Draws;

/// The smallest weight of a set whose renderer the statistics do not list.
pub const UNLISTED_WEIGHT: f64 = 0.001;

/// What the sets are chosen from.
#[derive(Debug, Clone, Copy)]
pub struct Choice<'a> {
    /// The catalogue.
    pub catalog: &'a Catalog,
    /// The OS of the device.
    pub os: OsName,
    /// Sets of origin `test` may be chosen (tests only).
    pub test_data: bool,
    /// The computer the profile runs on.
    pub host: Option<&'a HostFacts>,
    /// The most logical processors the device can have.
    pub most_cores: u16,
}

fn class_name(class: DeviceClass) -> &'static str {
    match class {
        DeviceClass::Desktop => "desktop",
        DeviceClass::Laptop => "laptop",
    }
}

/// The sets of a class that go with this computer's GPU, whatever its processor.
fn like_the_gpu<'a>(from: &Choice<'a>, class: DeviceClass) -> Vec<&'a GpuSetRecord> {
    let catalog = from.catalog;
    let adapters = from.host.map(HostFacts::adapters).unwrap_or_default();
    let mut sets: Vec<&GpuSetRecord> = catalog
        .gpu_sets
        .iter()
        .filter(|g| g.os == from.os && g.classes.iter().any(|c| c == class_name(class)))
        .filter(|g| g.source.origin != Origin::Carried)
        .filter(|g| from.test_data || g.source.origin != Origin::Test)
        .filter(|g| catalog.own.is_some() || vendor_fits(g, &adapters))
        .collect();
    // The values of an older Chrome are for the profiles that have them.
    let of_now = |g: &GpuSetRecord| catalog.own_gpu().is_none_or(|own| same_limits(own, g));
    let fits = |g: &GpuSetRecord| {
        memory_fits(g, &adapters) && draws_like(g, catalog, &adapters) && of_now(g)
    };
    // Once the computer's own card is known, a card like it is all there is to claim.
    if catalog.own.is_some() || sets.iter().any(|g| fits(g)) {
        sets.retain(|g| fits(g));
    }
    sets
}

/// Processors and memory of the computer the profile runs on.
fn at_hand(from: &Choice<'_>) -> AtHand {
    AtHand {
        cores: from.host.map_or(0, |h| h.cores),
        memory_gb: from.host.map_or(0, |h| h.memory_gb),
    }
}

/// What the weakest computer sold with the set's card had.
pub fn sold(from: &Choice<'_>, set: &GpuSetRecord) -> Option<SoldIn> {
    from.catalog.sold_with(set, at_hand(from))
}

/// The numbers of logical processors that go with the set's card and that the profile can have; empty when any can.
pub fn chip_cores(from: &Choice<'_>, set: &GpuSetRecord) -> Vec<u16> {
    let mut cores = from.catalog.chip_cores(set, at_hand(from));
    cores.retain(|cores| *cores <= from.most_cores);
    cores
}

/// The logical processors of the weakest computer sold with the set's card.
fn least_cores(from: &Choice<'_>, set: &GpuSetRecord) -> u16 {
    sold(from, set).map_or(0, |sold| sold.least_cores)
}

fn candidates<'a>(from: &Choice<'a>, class: DeviceClass) -> Vec<&'a GpuSetRecord> {
    let mut sets = like_the_gpu(from, class);
    // A desktop is what is left for a computer with fewer than any that was sold with the card: people put cards into
    // any of them, but the graphics of a processor come with its own number.
    let anywhere = |set: &GpuSetRecord| {
        let of_a_chip = !from.catalog.chip_cores(set, at_hand(from)).is_empty();
        class == DeviceClass::Desktop && (from.catalog.is_own(set) || !of_a_chip)
    };
    sets.retain(|set| anywhere(set) || least_cores(from, set) <= from.most_cores);
    sets
}

/// How common a set's GPU is among real Chrome devices of its OS.
fn weight(catalog: &Catalog, set: &GpuSetRecord) -> f64 {
    let stats = catalog.hardware.iter().find(|h| h.os == set.os);
    let listed = stats.and_then(|s| {
        s.gpu_renderers
            .iter()
            .find(|r| r.renderer == set.unmasked_renderer)
    });
    let card = family::card_of(&catalog.gpu_cards, set).map(|(_, card)| card.share);
    card.or(listed.map(|r| r.share))
        .map_or(UNLISTED_WEIGHT, |share| share.max(UNLISTED_WEIGHT / 10.0))
}

/// How common the GPUs of a class are that can be chosen; 0 when there is none.
pub fn class_weight(from: &Choice<'_>, class: DeviceClass) -> f64 {
    candidates(from, class)
        .into_iter()
        .map(|set| weight(from.catalog, set))
        .sum()
}

/// Why there is no set at all: the catalogue has none, and the computer's own card was not read.
pub fn unread(os: OsName) -> GenerateError {
    GenerateError(format!(
        "nothing is known of this computer's graphics card yet, and no other goes with it on {}: the service reads \
         the card once an engine is installed",
        super::os::key(os)
    ))
}

/// Why there is no set of a class.
fn none(from: &Choice<'_>, class: DeviceClass) -> GenerateError {
    let class_name = class_name(class);
    let least = like_the_gpu(from, class)
        .into_iter()
        .map(|set| least_cores(from, set))
        .min();
    match least {
        Some(least) => GenerateError(format!(
            "every {class_name} with a graphics card like this computer's has at least {least} logical processors, \
             the profile can claim {}",
            from.most_cores
        )),
        None if from.catalog.own.is_some() => GenerateError(format!(
            "this computer's graphics card is not one of a {} {class_name}",
            super::os::key(from.os)
        )),
        None => unread(from.os),
    }
}

/// Draws a GPU set.
pub fn gpu<'a>(
    from: &Choice<'a>,
    class: DeviceClass,
    draws: &mut Draws,
) -> GenerateResult<&'a GpuSetRecord> {
    let candidates = candidates(from, class);
    let weights: Vec<f64> = candidates.iter().map(|g| weight(from.catalog, g)).collect();
    let index = draws.weighted(&weights).ok_or_else(|| none(from, class))?;
    Ok(candidates[index])
}
