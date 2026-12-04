//! The GPU set: one of the catalogue's sets for the OS and device class, weighted by how often real Chrome devices
//! of that OS report its renderer.

use lb_api::methods::fingerprint::generate::DeviceClass;
use lb_catalog::Catalog;
use lb_catalog::records::Origin;
use lb_catalog::records::gpu::GpuSetRecord;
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

/// Whether the catalogue has a GPU set for the OS and class.
pub fn available(catalog: &Catalog, os: OsName, class: DeviceClass, test_data: bool) -> bool {
    catalog.gpu_sets.iter().any(|g| {
        g.os == os
            && g.classes.iter().any(|c| c == class_name(class))
            && (test_data || g.source.origin != Origin::Test)
    })
}

/// Draws a GPU set.
pub fn gpu<'a>(
    catalog: &'a Catalog,
    os: OsName,
    class: DeviceClass,
    test_data: bool,
    draws: &mut Draws,
) -> GenerateResult<&'a GpuSetRecord> {
    let candidates: Vec<&GpuSetRecord> = catalog
        .gpu_sets
        .iter()
        .filter(|g| g.os == os && g.classes.iter().any(|c| c == class_name(class)))
        .filter(|g| test_data || g.source.origin != Origin::Test)
        .collect();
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
            &format!("{} {}", super::os::key(os), class_name(class)),
        )
    })?;
    Ok(candidates[index])
}
