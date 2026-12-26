//! A generated device is one that was sold: its card, processors and screen are found together in a real computer,
//! whatever computer the profile is made on, and there are still many different ones.

use std::collections::BTreeSet;

use lb_api::methods::fingerprint::generate::{DeviceClass, FingerprintRequest};
use lb_catalog::{Catalog, builtin};
use lb_generator::{classes, generate};
use lb_platform::host::{HostFacts, HostGpu};
use lb_profile_schema::device::look::Look;
use lb_profile_schema::device::os::OsName;
use lb_profile_schema::{Device, Seed};

/// Panels of laptops and tablets, which no desktop has as its only screen, in physical pixels.
const NOT_IN_DESKTOPS: [[f64; 2]; 3] = [[1920.0, 1280.0], [2880.0, 1800.0], [2880.0, 1920.0]];

/// Screens no laptop with a Turing card had, in physical pixels.
const NOT_IN_LAPTOPS: [[f64; 2]; 7] = [
    [1366.0, 768.0],
    [1440.0, 900.0],
    [1280.0, 1024.0],
    [1920.0, 1280.0],
    [2880.0, 1920.0],
    [2560.0, 1080.0],
    [3440.0, 1440.0],
];

fn seed(n: u32) -> Seed {
    let mut bytes = [0u8; 32];
    bytes[..4].copy_from_slice(&n.to_le_bytes());
    Seed::from_bytes(bytes)
}

fn host(cores: u16) -> HostFacts {
    HostFacts {
        os: "windows",
        arch: "x86_64",
        cores,
        gpus: vec![HostGpu::new("NVIDIA GeForce GTX 1660", Some(5966))],
        ..Default::default()
    }
}

fn catalogue() -> &'static Catalog {
    builtin::catalog().expect("catalogue")
}

fn device(request: &FingerprintRequest, n: u32, host: &HostFacts) -> Device {
    generate(request, &seed(n), catalogue(), false, Some(host))
        .expect("model")
        .device
}

fn is_laptop(device: &Device) -> bool {
    let set = catalogue().gpu(&device.gpu).expect("a GPU set");
    assert_eq!(set.classes.len(), 1, "{}", set.id.0);
    let laptop = set.classes[0] == "laptop";
    assert_eq!(device.screens[0].internal, laptop, "{}", set.id.0);
    laptop
}

fn is_one_of(device: &Device, sizes: &[[f64; 2]]) -> bool {
    let screen = &device.screens[0];
    let physical = [screen.width, screen.height].map(|css| f64::from(css) * screen.dpr);
    let same = |known: &[f64; 2]| (0..2).all(|i| (known[i] - physical[i]).abs() < 2.0);
    sizes.iter().any(same)
}

/// What 3000 profiles made on a computer are: laptops, cards, different looks, different devices.
#[derive(Debug, Default)]
struct Made {
    laptops: usize,
    cards: BTreeSet<String>,
    looks: BTreeSet<String>,
    devices: BTreeSet<String>,
}

fn made_on(cores: u16) -> Made {
    let host = host(cores);
    let mut made = Made::default();
    for n in 0..3000 {
        let device = device(&FingerprintRequest::default(), n, &host);
        let claimed = device.cpu.cores;
        assert!(claimed <= cores, "seed {n}: {claimed} of {cores}");
        if is_laptop(&device) {
            made.laptops += 1;
            assert!(claimed >= 8, "seed {n}: a laptop with {claimed}");
            assert!(!is_one_of(&device, &NOT_IN_LAPTOPS), "seed {n}");
        } else {
            assert!(
                claimed >= 4.min(cores),
                "seed {n}: a desktop with {claimed}"
            );
            assert!(!is_one_of(&device, &NOT_IN_DESKTOPS), "seed {n}");
        }
        assert!(device.memory_gb.0 >= 8, "seed {n}: {:?}", device.memory_gb);
        let screen = &device.screens[0];
        assert_eq!((screen.color_depth, screen.hdr), (24, false), "seed {n}");
        made.cards.insert(device.gpu.set.0.clone());
        made.looks.insert(format!("{:?}", Look::of(&device)));
        made.devices.insert(format!(
            "{} {claimed} {:?} {}x{}/{}@{}",
            device.gpu.set.0,
            device.memory_gb,
            screen.width,
            screen.height,
            screen.avail_height,
            screen.dpr
        ));
    }
    println!(
        "{cores} threads: {} laptops, {} cards, {} looks, {} devices",
        made.laptops,
        made.cards.len(),
        made.looks.len(),
        made.devices.len()
    );
    made
}

#[test]
fn a_small_computer_makes_desktops_only() {
    for cores in [4, 6] {
        let made = made_on(cores);
        assert_eq!(made.laptops, 0, "{cores} threads");
        assert_eq!(made.cards.len(), 7, "{cores} threads: {:?}", made.cards);
        assert!(made.looks.len() > 100, "{cores} threads");
        assert!(made.devices.len() > 200, "{cores} threads");
    }
}

#[test]
fn a_computer_with_fewer_processors_than_any_that_was_sold_still_makes_desktops() {
    let made = made_on(2);
    assert_eq!(made.laptops, 0);
    assert_eq!(made.cards.len(), 7, "{:?}", made.cards);
}

#[test]
fn a_computer_with_little_memory_claims_no_more_than_it_has() {
    // 3: a computer with 4 GB whose graphics keep a part of them.
    for memory_gb in [3, 4, 6] {
        let host = HostFacts {
            memory_gb,
            ..host(4)
        };
        for n in 0..100 {
            let device = device(&FingerprintRequest::default(), n, &host);
            assert_eq!(device.memory_gb.0, 4, "seed {n}, {memory_gb} GB");
        }
    }
}

#[test]
fn few_devices_have_much_memory_and_few_processors() {
    let many = |cores: u16| {
        let made = (0..2000).map(|n| device(&FingerprintRequest::default(), n, &host(cores)));
        made.filter(|d| d.cpu.cores == 4 && d.memory_gb.0 >= 32)
            .count()
    };
    assert!((1..120).contains(&many(4)), "{}", many(4));
}

#[test]
fn a_larger_computer_makes_laptops_that_were_sold() {
    for cores in [8, 16] {
        let made = made_on(cores);
        assert!((300..1500).contains(&made.laptops), "{cores}: {made:?}");
        assert_eq!(made.cards.len(), 17, "{cores} threads: {:?}", made.cards);
        assert!(made.looks.len() > 150, "{cores} threads");
        assert!(made.devices.len() > 600, "{cores} threads");
    }
}

#[test]
fn a_wish_no_sold_computer_meets_is_refused_with_the_reason() {
    let laptop = FingerprintRequest {
        class: Some(DeviceClass::Laptop),
        ..Default::default()
    };
    let refused = generate(&laptop, &seed(1), catalogue(), false, Some(&host(6)))
        .expect_err("a laptop with 6 logical processors");
    assert!(refused.0.contains("at least 8"), "{refused}");
    assert!(refused.0.contains("can claim 6"), "{refused}");
    assert!(is_laptop(&device(&laptop, 1, &host(8))));
}

#[test]
fn the_kinds_of_computers_it_can_be_are_known_beforehand() {
    let on = |cores| classes(catalogue(), OsName::Windows, Some(&host(cores)));
    assert_eq!(on(6), [DeviceClass::Desktop]);
    assert_eq!(on(8), [DeviceClass::Desktop, DeviceClass::Laptop]);
}

#[test]
fn a_wanted_number_of_processors_chooses_the_form() {
    let mut request = FingerprintRequest::default();
    request.constraints.cores = Some(4);
    for n in 0..300 {
        let device = device(&request, n, &host(16));
        assert_eq!(device.cpu.cores, 4, "seed {n}");
        assert!(!is_laptop(&device), "seed {n}");
    }
}
