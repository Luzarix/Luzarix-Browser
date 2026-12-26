//! What a profile claims stays within the computer it is made on: its cores, its GPU's vendor and generation.

use std::collections::BTreeMap;

use lb_api::methods::fingerprint::generate::{DeviceClass, FingerprintRequest};
use lb_catalog::records::Origin;
use lb_catalog::{Catalog, builtin};
use lb_generator::generate;
use lb_platform::host::{HostFacts, HostGpu, HostScreen};
use lb_profile_schema::Seed;
use lb_profile_schema::device::Device;
use lb_profile_schema::device::battery::Battery;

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

/// The built-in catalogue after the service read a card nobody recorded.
fn with_own(renderer: &str, class: &str, memory_mb: u32) -> Catalog {
    let builtin = builtin::catalog().expect("catalogue");
    let mut set = builtin.gpu_sets.first().expect("a set").clone();
    set.id.0 = "this-computer/own-1a2b3c4d".into();
    set.source.origin = Origin::ThisComputer;
    set.classes = vec![class.into()];
    set.unmasked_renderer = format!("ANGLE ({renderer} Direct3D11 vs_5_0 ps_5_0, D3D11)");
    set.vram_mb = Some(memory_mb);
    let mut catalog = builtin.with_gpu_sets(vec![set.clone()]).expect("catalogue");
    catalog.own = Some(set.reference());
    catalog
}

#[test]
fn a_computer_without_a_recorded_card_has_its_own() {
    let name = "Intel(R) UHD Graphics 620";
    let host = HostFacts {
        os: "windows",
        arch: "x86_64",
        cores: 8,
        memory_gb: 16,
        // The second card of the laptop does not draw its pages.
        gpus: vec![
            HostGpu::new(name, Some(128)),
            HostGpu::new("NVIDIA GeForce GTX 1650", Some(3962)),
        ],
        ..Default::default()
    };
    let request = FingerprintRequest::default();
    let before = builtin::catalog().expect("catalogue");
    let alone = HostFacts {
        gpus: vec![HostGpu::new(name, Some(128))],
        ..host.clone()
    };
    let refused = generate(&request, &seed(0), before, false, Some(&alone));
    let why = refused.expect_err("nothing is known of the card").0;
    assert!(why.contains("once an engine is installed"), "{why}");

    let catalog = with_own(&format!("Intel, {name} (0x00005917)"), "laptop", 128);
    for n in 0..200 {
        let model = generate(&request, &seed(n), &catalog, false, Some(&host)).expect("model");
        assert_eq!(model.device.gpu.set.0, "this-computer/own-1a2b3c4d");
        assert_ne!(model.device.battery, Battery::default(), "seed {n}");
        // The graphics are a part of the processor: both come together.
        assert_eq!(model.device.cpu.cores, 8, "seed {n}");
    }
    let desktop = FingerprintRequest {
        class: Some(DeviceClass::Desktop),
        ..Default::default()
    };
    let why = generate(&desktop, &seed(0), &catalog, false, Some(&host));
    assert!(
        why.expect_err("a laptop's card")
            .0
            .contains("not one of a windows desktop")
    );
    let like = lb_generator::like_host(&with_screen(host), &catalog, &seed(0)).expect("model");
    assert_eq!(like.device.gpu.set.0, "this-computer/own-1a2b3c4d");
}

#[test]
fn a_card_of_a_listed_generation_has_sisters_and_its_computer_may_be_weak() {
    let renderer = "NVIDIA, NVIDIA GeForce RTX 5060 Laptop GPU (0x00002D59)";
    let catalog = with_own(renderer, "laptop", 7948);
    let host = HostFacts {
        os: "windows",
        arch: "x86_64",
        // Fewer than any laptop the lists know with this card.
        cores: 8,
        memory_gb: 16,
        gpus: vec![HostGpu::new(
            "NVIDIA GeForce RTX 5060 Laptop GPU",
            Some(7948),
        )],
        ..Default::default()
    };
    let mut seen = BTreeMap::new();
    for n in 0..300 {
        let request = FingerprintRequest::default();
        let model = generate(&request, &seed(n), &catalog, false, Some(&host)).expect("model");
        let gpu = catalog.gpu(&model.device.gpu).expect("a GPU set");
        assert!(gpu.unmasked_renderer.contains("RTX 50"), "seed {n}");
        *seen.entry(gpu.unmasked_renderer.clone()).or_insert(0) += 1;
    }
    assert!(seen.len() >= 2, "{seen:#?}");
    assert!(seen.keys().any(|r| r.contains("0x00002D59")), "{seen:#?}");
}

#[test]
fn a_card_nobody_listed_is_in_no_weak_computer_but_its_own() {
    let catalog = with_own("AMD, AMD Radeon RX 6600 (0x000073FF)", "desktop", 8156);
    let models = |cores: u16, memory_gb: u16| {
        let host = HostFacts {
            os: "windows",
            cores,
            memory_gb,
            gpus: vec![HostGpu::new("AMD Radeon RX 6600", Some(8156))],
            ..Default::default()
        };
        let request = FingerprintRequest::default();
        let model = |n| generate(&request, &seed(n), &catalog, false, Some(&host)).expect("model");
        (0..300).map(|n| model(n).device).collect::<Vec<_>>()
    };
    let weak = |d: &Device| d.cpu.cores < 4 || d.memory_gb.0 < 8;
    assert!(!models(12, 16).iter().any(weak));
    assert!(models(2, 4).iter().all(|d| d.cpu.cores == 2));
}

fn with_screen(host: HostFacts) -> HostFacts {
    let screen = HostScreen {
        width: 1920,
        height: 1080,
        left: 0,
        top: 0,
        avail_width: 1920,
        avail_height: 1032,
        avail_left: 0,
        avail_top: 0,
        dpr: 1.0,
        primary: true,
    };
    HostFacts {
        screens: vec![screen],
        ..host
    }
}
