//! The GPU set: one of the catalogue's sets for the OS and device class, weighted by how often real Chrome devices
//! of that OS report its renderer. With the host known, only sets of the host GPU's vendor: the page sees the real
//! GPU's rendering and compute output, so the claimed one must be of its family (register row 34).

use lb_api::methods::fingerprint::generate::DeviceClass;
use lb_catalog::Catalog;
use lb_catalog::collected::gpu_vendor;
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

/// Whether a set is of a vendor of the host's real GPUs (any set when the host is unknown).
pub fn fits_host(gpu: &GpuSetRecord, host: Option<&HostFacts>) -> bool {
    let Some(host) = host else { return true };
    let vendors: Vec<String> = host
        .gpus
        .iter()
        .map(|g| gpu_vendor(g))
        .filter(|v| v != "microsoft")
        .collect();
    vendors.is_empty() || vendors.contains(&gpu_vendor(&gpu.unmasked_renderer))
}

fn candidates<'a>(
    catalog: &'a Catalog,
    os: OsName,
    class: DeviceClass,
    test_data: bool,
    host: Option<&HostFacts>,
) -> Vec<&'a GpuSetRecord> {
    catalog
        .gpu_sets
        .iter()
        .filter(|g| g.os == os && g.classes.iter().any(|c| c == class_name(class)))
        .filter(|g| test_data || g.source.origin != Origin::Test)
        .filter(|g| fits_host(g, host))
        .collect()
}

/// Whether the catalogue has a GPU set for the OS and class (and the host).
pub fn available(
    catalog: &Catalog,
    os: OsName,
    class: DeviceClass,
    test_data: bool,
    host: Option<&HostFacts>,
) -> bool {
    !candidates(catalog, os, class, test_data, host).is_empty()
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
    let stats = catalog.hardware.iter().find(|h| h.os == os);
    let weights: Vec<f64> = candidates
        .iter()
        .map(|g| {
            let listed = stats.and_then(|s| {
                s.gpu_renderers
                    .iter()
                    .find(|r| r.renderer == g.unmasked_renderer)
            });
            listed.map_or(UNLISTED_WEIGHT, |r| r.share.max(UNLISTED_WEIGHT))
        })
        .collect();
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
