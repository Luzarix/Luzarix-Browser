//! Generation is deterministic, every model is a valid `lbp/1` device whose catalogue references resolve, and
//! drawn values follow the statistics.

use std::collections::BTreeMap;

use lb_api::methods::fingerprint::generate::{DeviceClass, FingerprintRequest};
use lb_catalog::records::hardware::CoreShare;
use lb_catalog::{Catalog, builtin};
use lb_generator::generate;
use lb_profile_schema::Seed;
use lb_profile_schema::device::os::OsName;
use lb_profile_schema::locale::CountryCode;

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

fn device_schema() -> jsonschema::Validator {
    let schema = lb_profile_schema::schema::profile_schema();
    let device = serde_json::json!({"$defs": schema["$defs"].clone(), "$ref": "#/$defs/Device"});
    jsonschema::validator_for(&device).expect("schema")
}

#[test]
fn the_same_seed_gives_the_same_model() {
    let catalog = catalogue();
    let request = FingerprintRequest {
        country: Some(CountryCode("DE".into())),
        ..Default::default()
    };
    let a = generate(&request, &seed(7), &catalog, true, None).expect("model");
    let b = generate(&request, &seed(7), &catalog, true, None).expect("model");
    assert_eq!(a, b);
    let c = generate(&request, &seed(8), &catalog, true, None).expect("model");
    assert_ne!(a.noise, c.noise);
    assert_eq!(a.language, "de-DE");
    assert_eq!(a.device.fonts.set.0, "windows-11/de-DE");
}

/// A profile around a generated device (the example profile's other parts).
fn profile_of(device: &lb_profile_schema::Device) -> lb_profile_schema::Profile {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../../../docs/reference/examples/profile-windows11-desktop.json");
    let mut value: serde_json::Value =
        serde_json::from_slice(&std::fs::read(path).expect("example")).expect("json");
    value["device"] = serde_json::to_value(device).expect("device");
    serde_json::from_value(value).expect("profile")
}

#[test]
fn every_model_is_valid_and_resolves() {
    let catalog = catalogue();
    let schema = device_schema();
    for n in 0..300 {
        let class = if n % 2 == 0 {
            DeviceClass::Laptop
        } else {
            DeviceClass::Desktop
        };
        let request = FingerprintRequest {
            class: Some(class),
            ..Default::default()
        };
        let model = generate(&request, &seed(n), &catalog, true, None).expect("model");
        let value = serde_json::to_value(&model.device).expect("json");
        let errors: Vec<String> = schema.iter_errors(&value).map(|e| e.to_string()).collect();
        assert!(errors.is_empty(), "seed {n}: {errors:?}");
        assert!(catalog.gpu(&model.device.gpu).is_some());
        assert!(catalog.font_families(&model.device.fonts).is_some());
        assert!(catalog.voices(&model.device.voices).is_some());
        let profile = profile_of(&model.device);
        let report = lb_validator::validate(&lb_validator::Context {
            profile: &profile,
            state: None,
            catalog: &catalog,
            host_os: None,
            host: None,
            twins: Default::default(),
        });
        let errors: Vec<_> = report
            .findings
            .iter()
            .filter(|f| f.level == lb_profile_schema::validation::Level::Error)
            .collect();
        assert!(errors.is_empty(), "seed {n}: validator errors {errors:?}");
        let screen = &model.device.screens[0];
        assert!(screen.avail_height <= screen.height && screen.avail_width <= screen.width);
    }
}

#[test]
fn a_windows_11_device_has_a_screen_of_windows_11() {
    let catalog = catalogue();
    let request = FingerprintRequest::default();
    let mut taskbars: BTreeMap<u32, u32> = BTreeMap::new();
    for n in 0..2000 {
        let device = generate(&request, &seed(n), &catalog, true, None)
            .expect("model")
            .device;
        assert_eq!(device.os.version.0, "11");
        let screen = &device.screens[0];
        let window = device.window.as_ref().expect("window");
        assert!(
            f64::from(screen.height) * screen.dpr >= 720.0,
            "seed {n}: Windows 11 does not run on {} lines",
            screen.height
        );
        assert_eq!(window.height, screen.avail_height, "seed {n}");
        *taskbars
            .entry(screen.height - screen.avail_height)
            .or_default() += 1;
    }
    // 48 CSS pixels at every scale (Windows 10: 40 or 30), or a taskbar that hides itself.
    assert_eq!(taskbars.keys().copied().collect::<Vec<_>>(), [0, 48]);
    assert!(taskbars[&48] > 9 * taskbars[&0], "{taskbars:?}");
}

/// The core counts of 4000 devices of a class follow the statistics' part of that class.
fn core_counts_follow_the_statistics(class: DeviceClass) {
    let catalog = catalogue();
    let mut stats = catalog.hardware.iter();
    let stats = stats.find(|h| h.os == OsName::Windows).expect("stats");
    // The weakest computers with the cards of the catalogue: 4 threads for desktops, 8 for laptops.
    let least = |s: &CoreShare| s.value >= if class == DeviceClass::Laptop { 8 } else { 4 };
    let of_class = |s: &CoreShare| {
        let desktops = s.desktops.expect("the part of desktops");
        s.share
            * match class {
                DeviceClass::Desktop => desktops,
                DeviceClass::Laptop => 1.0 - desktops,
            }
    };
    let shares: Vec<&CoreShare> = stats.cores.iter().filter(|s| least(s)).collect();
    let whole: f64 = shares.iter().map(|s| of_class(s)).sum();
    let request = FingerprintRequest {
        class: Some(class),
        ..Default::default()
    };
    let mut counts: BTreeMap<u16, u32> = BTreeMap::new();
    let runs = 4000;
    for n in 0..runs {
        let model = generate(&request, &seed(n), &catalog, false, None).expect("model");
        *counts.entry(model.device.cpu.cores).or_default() += 1;
    }
    for share in shares {
        let seen = f64::from(*counts.get(&share.value).unwrap_or(&0)) / f64::from(runs);
        let wanted = of_class(share) / whole;
        assert!(
            (seen - wanted).abs() < 0.03,
            "{class:?}, {} cores: {seen:.3} vs {wanted:.3}",
            share.value
        );
    }
}

#[test]
fn core_counts_of_desktops_and_laptops_follow_the_statistics() {
    core_counts_follow_the_statistics(DeviceClass::Desktop);
    core_counts_follow_the_statistics(DeviceClass::Laptop);
}

#[test]
fn real_data_makes_a_windows_desktop_and_missing_data_is_a_clear_error() {
    let catalog = builtin::catalog().expect("catalogue");
    let desktop = FingerprintRequest {
        class: Some(DeviceClass::Desktop),
        ..Default::default()
    };
    let model =
        generate(&desktop, &seed(1), catalog, false, None).expect("a desktop from reference data");
    let gpu = catalog.gpu(&model.device.gpu).expect("a GPU set");
    assert!(gpu.classes.contains(&"desktop".to_string()), "{}", gpu.id.0);
    let mac = FingerprintRequest {
        os: Some(OsName::Macos),
        ..Default::default()
    };
    assert!(
        generate(&mac, &seed(1), &catalogue(), true, None).is_err(),
        "no macOS data yet"
    );
}

#[test]
fn the_sets_are_those_of_the_country_s_language() {
    let catalog = catalogue();
    for (country, fonts, voices) in [
        ("AT", "windows-11/de-DE", "windows-11/de-DE"),
        ("MX", "windows-11/es-ES", "windows-11/es-MX"),
        ("JP", "windows-11/ja-JP", "windows-11/ja-JP"),
        ("EE", "windows-11/en-US", "windows-11/en-US"),
    ] {
        let request = FingerprintRequest {
            country: Some(CountryCode(country.into())),
            ..Default::default()
        };
        let device = generate(&request, &seed(3), &catalog, true, None)
            .expect("model")
            .device;
        assert_eq!(device.fonts.set.0, fonts, "{country}");
        assert_eq!(device.voices.set.0, voices, "{country}");
    }
}

#[test]
fn the_catalogue_has_the_keyboard_of_every_country() {
    let catalog = catalogue();
    for first in 'A'..='Z' {
        for second in 'A'..='Z' {
            let country = CountryCode(format!("{first}{second}"));
            let keyboard = lb_locale::computer(Some(&country)).keyboard;
            let layout = catalog.keyboard(OsName::Windows, keyboard);
            assert!(layout.is_some(), "{}: {keyboard}", country.0);
        }
    }
}
