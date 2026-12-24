//! The driver's forced anisotropic filtering (ADR 0012): rare, only with a GPU whose driver can force it, and no other
//! value of a model depends on it.

use std::collections::BTreeMap;

use lb_catalog::records::gpu::GpuSetRecord;
use lb_catalog::{Catalog, builtin};
use lb_generator::random::Draws;
use lb_generator::steps::graphics_driver::graphics_driver;
use lb_profile_schema::Seed;

const PROFILES: u32 = 20_000;

fn catalogue() -> Catalog {
    let mut files: Vec<(&str, &str)> = builtin::FILES.to_vec();
    files.push((
        "test/gpu.json",
        include_str!("fixtures/test-catalogue.json"),
    ));
    Catalog::from_files(files).expect("catalogue")
}

/// How many of [`PROFILES`] seeds get each level with `gpu`.
fn levels(gpu: &GpuSetRecord) -> BTreeMap<String, u32> {
    let mut counts = BTreeMap::new();
    for number in 0..PROFILES {
        let mut bytes = [0u8; 32];
        bytes[..4].copy_from_slice(&number.to_le_bytes());
        let seed = Seed::from_bytes(bytes);
        let draw = || graphics_driver(gpu, &mut Draws::new(&seed, "graphics_driver"));
        assert_eq!(draw(), draw(), "one seed, one setting");
        if let Some(driver) = draw() {
            let level = driver["anisotropic_filtering"].as_str().expect("a level");
            *counts.entry(level.to_string()).or_default() += 1;
        }
    }
    counts
}

#[test]
fn few_nvidia_pcs_force_a_level_and_no_other_gpu_does() {
    let catalog = catalogue();
    let sets = || catalog.gpu_sets.iter();
    let nvidia = sets()
        .find(|set| set.unmasked_renderer.contains("NVIDIA"))
        .expect("an NVIDIA set");
    let counts = levels(nvidia);
    let share = f64::from(counts.values().sum::<u32>()) / f64::from(PROFILES);
    assert!((0.04..0.06).contains(&share), "{share}: {counts:?}");
    let names: Vec<&str> = counts.keys().map(String::as_str).collect();
    assert_eq!(names, ["x16", "x2", "x4", "x8"]);
    assert!(counts["x16"] > counts["x8"] && counts["x8"] > counts["x4"]);
    let intel = sets()
        .find(|set| set.unmasked_renderer.contains("Intel"))
        .expect("an Intel set");
    assert!(levels(intel).is_empty());
}
