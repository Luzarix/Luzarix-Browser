//! A GPU set against this computer's adapters (`lb_catalog::host_gpu`).

use lb_catalog::host_gpu::{memory_fits, vendor_fits};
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
