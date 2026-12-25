//! What a profile claims stays within the computer it is made on: its cores, its GPU's vendor and generation.

use std::collections::BTreeMap;

use lb_api::methods::fingerprint::generate::FingerprintRequest;
use lb_catalog::{Catalog, builtin};
use lb_generator::generate;
use lb_platform::host::{HostFacts, HostGpu};
use lb_profile_schema::Seed;

fn catalogue() -> Catalog {
    let mut files: Vec<(&str, &str)> = builtin::FILES.to_vec();
    files.push((
        "test/gpu.json",
        include_str!("fixtures/test-catalogue.json"),
    ));
    Catalog::from_files(files).expect("catalogue")
}

fn seed(n: u32) -> Seed {
    let mut bytes = [0u8; 32];
    bytes[..4].copy_from_slice(&n.to_le_bytes());
    Seed::from_bytes(bytes)
}

#[test]
fn claimed_hardware_stays_within_the_host() {
    let catalog = catalogue();
    let host = HostFacts {
        os: "windows",
        arch: "x86_64",
        cores: 6,
        gpus: vec![
            HostGpu::new("Intel(R) Iris(R) Xe Graphics", None),
            HostGpu::new("Microsoft Basic Render Driver", None),
        ],
        ..Default::default()
    };
    for n in 0..200 {
        let model = generate(
            &FingerprintRequest::default(),
            &seed(n),
            &catalog,
            true,
            Some(&host),
        )
        .expect("model");
        assert!(
            model.device.cpu.cores <= 6,
            "seed {n}: {} cores",
            model.device.cpu.cores
        );
        let gpu = catalog.gpu(&model.device.gpu).expect("gpu");
        assert!(
            gpu.unmasked_renderer.contains("Intel"),
            "seed {n}: {}",
            gpu.unmasked_renderer
        );
    }
}

/// The GPUs of 300 profiles on a computer with one card, by how many profiles have each.
fn cards_on(name: &str, memory_mb: u32) -> BTreeMap<String, u32> {
    let catalog = builtin::catalog().expect("catalogue");
    let host = HostFacts {
        os: "windows",
        arch: "x86_64",
        cores: 8,
        gpus: vec![HostGpu::new(name, Some(memory_mb))],
        ..Default::default()
    };
    let mut seen = BTreeMap::new();
    for n in 0..300 {
        let request = FingerprintRequest::default();
        let model = generate(&request, &seed(n), catalog, false, Some(&host)).expect("model");
        let gpu = catalog.gpu(&model.device.gpu).expect("a GPU set");
        *seen.entry(gpu.unmasked_renderer.clone()).or_default() += 1;
    }
    seen
}

#[test]
fn profiles_of_one_computer_have_different_cards_of_its_generation() {
    let seen = cards_on("NVIDIA GeForce GTX 1660", 5966);
    assert!(seen.len() >= 8, "{seen:#?}");
    assert!(seen.values().all(|count| *count < 150), "{seen:#?}");
    let beyond = [
        "RTX 2070",
        "RTX 2080",
        "RTX 2060 (0x00001F08)",
        "2060 SUPER",
    ];
    for renderer in seen.keys() {
        assert!(!beyond.iter().any(|b| renderer.contains(b)), "{renderer}");
    }
    let small = cards_on("NVIDIA GeForce GTX 1650", 3962);
    assert!(small.len() >= 3, "{small:#?}");
    assert!(small.keys().all(|r| r.contains("GTX 1650")), "{small:#?}");
}
