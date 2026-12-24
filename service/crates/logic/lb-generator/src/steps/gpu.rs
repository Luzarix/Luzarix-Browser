//! The GPU set: one of the catalogue's sets for the OS and device class, weighted by how often real Chrome devices
//! of that OS report its renderer. With the host known, only sets of the host GPU's vendor: the page sees the real
//! GPU's rendering and compute output, so the claimed one must be of its family (register row 34) — and, where the
//! catalogue has such a set, of its architecture, not faster and with no more video memory (ADR 0015).

use lb_api::methods::fingerprint::generate::DeviceClass;
use lb_catalog::Catalog;
use lb_catalog::family;
use lb_catalog::host_gpu::{family_fits, memory_fits, vendor_fits};
use lb_catalog::records::Origin;
use lb_catalog::records::gpu::GpuSetRecord;
use lb_platform::host::HostFacts;
use lb_profile_schema::device::os::OsName;

use crate::error::{GenerateResult, missing};
use crate::random::Draws;

/// The smallest weight of a set whose renderer the statistics do not list.
pub const UNLISTED_WEIGHT: f64 = 0.001;

fn class_name(class: DeviceClass) -> &'static str {
    match class {
        DeviceClass::Desktop => "desktop",
        DeviceClass::Laptop => "laptop",
    }
}

fn candidates<'a>(
    catalog: &'a Catalog,
    os: OsName,
    class: DeviceClass,
    test_data: bool,
    host: Option<&HostFacts>,
) -> Vec<&'a GpuSetRecord> {
    let adapters = host.map(HostFacts::adapters).unwrap_or_default();
    let mut sets: Vec<&GpuSetRecord> = catalog
        .gpu_sets
        .iter()
        .filter(|g| g.os == os && g.classes.iter().any(|c| c == class_name(class)))
        .filter(|g| test_data || g.source.origin != Origin::Test)
        .filter(|g| vendor_fits(g, &adapters))
        .collect();
    let fits = |g: &GpuSetRecord| {
        memory_fits(g, &adapters) && family_fits(g, &adapters, &catalog.gpu_cards)
    };
    if sets.iter().any(|g| fits(g)) {
        sets.retain(|g| fits(g));
    }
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

/// How common the GPUs of a class are that the catalogue has for the OS (and the host); 0 when it has none.
pub fn class_weight(
    catalog: &Catalog,
    os: OsName,
    class: DeviceClass,
    test_data: bool,
    host: Option<&HostFacts>,
) -> f64 {
    candidates(catalog, os, class, test_data, host)
        .into_iter()
        .map(|set| weight(catalog, set))
        .sum()
}

/// Draws a GPU set.
pub fn gpu<'a>(
    catalog: &'a Catalog,
    os: OsName,
    class: DeviceClass,
    test_data: bool,
    host: Option<&HostFacts>,
    draws: &mut Draws,
) -> GenerateResult<&'a GpuSetRecord> {
    let candidates = candidates(catalog, os, class, test_data, host);
    let weights: Vec<f64> = candidates.iter().map(|g| weight(catalog, g)).collect();
    let index = draws.weighted(&weights).ok_or_else(|| {
        missing(
            "GPU set",
            &format!(
                "{} {} (of this computer's GPU vendor)",
                super::os::key(os),
                class_name(class)
            ),
        )
    })?;
    Ok(candidates[index])
}
