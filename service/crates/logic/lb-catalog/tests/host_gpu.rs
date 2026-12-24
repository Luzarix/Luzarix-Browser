//! A GPU set against this computer's adapters (`lb_catalog::host_gpu`).

use std::collections::BTreeSet;

use lb_catalog::Catalog;
use lb_catalog::host_gpu::{family_fits, memory_fits, vendor_fits};
use lb_catalog::records::Origin;
use lb_catalog::records::gpu::GpuSetRecord;

/// The first built-in set, with another renderer and memory.
fn set(renderer: &str, vram_mb: Option<u32>) -> GpuSetRecord {
    let catalog = lb_catalog::builtin::catalog().expect("the built-in catalogue");
    let mut set = catalog.gpu_sets.first().expect("a GPU set").clone();
    set.unmasked_renderer = format!("ANGLE ({renderer} Direct3D11 vs_5_0 ps_5_0, D3D11)");
    set.vram_mb = vram_mb;
    set
}

const NVIDIA: &str = "NVIDIA GeForce GTX 1650";
const INTEL: &str = "Intel(R) UHD Graphics 630";

#[test]
fn a_set_needs_an_adapter_of_its_vendor() {
    let geforce = set("NVIDIA, NVIDIA GeForce GTX 1660 (0x00002184)", Some(5966));
    assert!(vendor_fits(
        &geforce,
        &[(INTEL, None), (NVIDIA, Some(4096))]
    ));
    assert!(!vendor_fits(&geforce, &[(INTEL, None)]));
    assert!(vendor_fits(&geforce, &[]), "an unknown computer");
    assert!(vendor_fits(
        &geforce,
        &[("Microsoft Basic Render Driver", None)]
    ));
}

#[test]
fn a_set_has_no_more_memory_than_the_adapter_of_its_vendor() {
    let geforce = set("NVIDIA, NVIDIA GeForce GTX 1660 (0x00002184)", Some(5966));
    assert!(memory_fits(&geforce, &[(NVIDIA, Some(6144))]));
    assert!(
        memory_fits(&geforce, &[(NVIDIA, Some(5900))]),
        "the same size"
    );
    assert!(!memory_fits(&geforce, &[(NVIDIA, Some(4096))]));
    assert!(!memory_fits(
        &geforce,
        &[(INTEL, Some(8192)), (NVIDIA, Some(4096))]
    ));
    assert!(
        memory_fits(&geforce, &[(NVIDIA, None)]),
        "the driver does not say"
    );
    let unknown = set("NVIDIA, NVIDIA GeForce GTX 1660 (0x00002184)", None);
    assert!(memory_fits(&unknown, &[(NVIDIA, Some(4096))]));
}

#[test]
fn integrated_gpus_share_the_system_memory() {
    let uhd = set("Intel, Intel(R) UHD Graphics 770 (0x00004680)", Some(1024));
    assert!(memory_fits(&uhd, &[(INTEL, Some(128))]));
}

fn builtin() -> &'static Catalog {
    lb_catalog::builtin::catalog().expect("the built-in catalogue")
}

fn named<'a>(catalog: &'a Catalog, id: &str) -> &'a GpuSetRecord {
    let found = catalog.gpu_sets.iter().find(|set| set.id.0 == id);
    found.unwrap_or_else(|| panic!("no set {id}"))
}

#[test]
fn a_recorded_card_stands_for_its_sisters() {
    let catalog = builtin();
    let recorded = named(catalog, "nvidia-geforce-gtx-1660-d3d11-win11");
    let sister = named(catalog, "nvidia-geforce-gtx-1650-1f82-d3d11-win11");
    assert_eq!(
        sister.unmasked_renderer,
        "ANGLE (NVIDIA, NVIDIA GeForce GTX 1650 (0x00001F82) Direct3D11 vs_5_0 ps_5_0, D3D11)"
    );
    assert_eq!(sister.webgl, recorded.webgl);
    assert_eq!(sister.webgpu, recorded.webgpu);
    assert_eq!(sister.source.origin, Origin::Derived);
    let renderers: BTreeSet<&str> = catalog
        .gpu_sets
        .iter()
        .map(|set| set.unmasked_renderer.as_str())
        .collect();
    assert_eq!(renderers.len(), catalog.gpu_sets.len(), "each card once");
}

#[test]
fn a_claimed_card_is_of_the_real_one_s_generation_and_not_noticeably_faster() {
    let catalog = builtin();
    let fits =
        |id: &str, host: &str| family_fits(named(catalog, id), &[(host, None)], &catalog.gpu_cards);
    let own = "NVIDIA GeForce GTX 1660";
    assert!(fits("nvidia-geforce-gtx-1660-d3d11-win11", own));
    assert!(fits("nvidia-geforce-gtx-1650-1f82-d3d11-win11", own));
    assert!(fits("nvidia-geforce-gtx-1660-ti-2182-d3d11-win11", own));
    assert!(!fits("nvidia-geforce-rtx-2060-1f08-d3d11-win11", own));
    let fastest = "nvidia-geforce-rtx-2080-ti-1e07-d3d11-win11";
    assert!(!fits(fastest, own));
    assert!(fits(fastest, "NVIDIA GeForce RTX 2080 Ti"));
    assert!(fits(fastest, "NVIDIA A Card Nobody Knows"), "not known");
}
