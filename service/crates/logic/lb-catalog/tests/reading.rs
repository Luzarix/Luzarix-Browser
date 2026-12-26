//! The set of the card a service read on its computer (`lb_catalog::reading`, ADR 0017). The fixture is what the
//! engine 159.0.8154.58 answered on a computer with a GTX 1660.

use lb_catalog::host_gpu::draws_like;
use lb_catalog::reading::{Computer, GpuReading, record, same_values};
use lb_catalog::records::gpu::GpuSetRecord;
use lb_catalog::records::{Origin, Record};
use lb_catalog::{Catalog, builtin};
use lb_profile_schema::device::os::OsName;

const REAL: &str = include_str!("fixtures/reading-gtx-1660.json");
const GEFORCE: &str = "NVIDIA GeForce GTX 1660";
const NUMBER: &str = "(0x00002184)";

fn reading() -> GpuReading {
    serde_json::from_str(REAL).expect("the reading")
}

/// The same answers of another card.
fn reading_of(vendor: &str, name: &str, number: &str) -> GpuReading {
    let text = REAL
        .replace("Google Inc. (NVIDIA)", &format!("Google Inc. ({vendor})"))
        .replace("ANGLE (NVIDIA", &format!("ANGLE ({vendor}"))
        .replace(&format!("{GEFORCE} {NUMBER}"), &format!("{name} {number}"));
    serde_json::from_str(&text).expect("the reading")
}

fn computer(class: &str, adapter: &str, memory: u32) -> Computer {
    Computer {
        os: OsName::Windows,
        class: class.into(),
        adapters: vec![("Another".into(), None), (adapter.into(), Some(memory))],
        browser: "159.0.8154.58".into(),
        read_on: "2026-12-26".into(),
    }
}

/// The built-in catalogue after the service read `set` as the computer's own.
fn with_own(set: &GpuSetRecord) -> Catalog {
    let builtin = builtin::catalog().expect("the built-in catalogue");
    let mut catalog = builtin
        .with_gpu_sets(vec![set.clone()])
        .expect("a catalogue");
    catalog.own = Some(set.reference());
    catalog
}

#[test]
fn the_engine_reads_what_genuine_chrome_recorded() {
    let set = record(reading(), &computer("desktop", GEFORCE, 5966)).expect("a set");
    let builtin = builtin::catalog().expect("the built-in catalogue");
    let recorded = builtin.gpu_sets.iter().find(|r| same_values(r, &set));
    let recorded = recorded.expect("the values of the recorded GTX 1660");
    assert_eq!(recorded.id.0, "nvidia-geforce-gtx-1660-d3d11-win11");
    assert_eq!(recorded.vram_mb, set.vram_mb);
}

#[test]
fn a_card_nobody_recorded_gets_a_set_of_its_own() {
    let name = "AMD Radeon(TM) R3 Graphics";
    let read = || reading_of("AMD", name, "(0x000098E4)");
    let set = record(read(), &computer("laptop", name, 128)).expect("a set");
    assert!(
        set.id
            .0
            .starts_with("this-computer/amd-radeon-tm-r3-graphics-")
    );
    assert_eq!(set.source().origin, Origin::ThisComputer);
    assert_eq!(
        (set.vram_mb, set.classes.as_slice()),
        (Some(128), &["laptop".to_string()][..])
    );
    let again = record(read(), &computer("laptop", name, 128)).expect("a set");
    assert_eq!(again.id, set.id, "the same values, the same id");
    let other = record(read(), &computer("desktop", name, 128)).expect("a set");
    assert_ne!(other.id, set.id);
    let catalog = with_own(&set);
    assert_eq!(catalog.own_gpu(), Some(&set));
    let like = |g: &&GpuSetRecord| draws_like(g, &catalog, &[(name, Some(128))]);
    let fitting: Vec<_> = catalog.gpu_sets.iter().filter(like).collect();
    assert_eq!(
        fitting,
        [&set],
        "a card of no known architecture stands alone"
    );
}

#[test]
fn a_card_of_a_known_architecture_brings_its_sisters() {
    let mut read = reading_of("NVIDIA", "NVIDIA GeForce GTX 1650", "(0x00001F82)");
    if let Some(webgl) = &mut read.webgl {
        webgl.webgl.extensions.pop();
    }
    let set = record(read, &computer("desktop", "NVIDIA GeForce GTX 1650", 3962)).expect("a set");
    let catalog = with_own(&set);
    let own = [("NVIDIA GeForce GTX 1650", Some(3962))];
    let like = |g: &&GpuSetRecord| draws_like(g, &catalog, &own);
    let ids: Vec<&str> = catalog
        .gpu_sets
        .iter()
        .filter(like)
        .map(|g| g.id.0.as_str())
        .collect();
    let read_here = |id: &&&str| id.starts_with("this-computer/nvidia-geforce-");
    let made = ids.iter().filter(read_here).count();
    assert!(made > 1, "{ids:?}");
    assert_eq!(ids.len(), made * 2, "the recorded ones too: {ids:?}");
    let fast = |id: &&str| id.contains("rtx-2080");
    assert!(!ids.iter().any(fast), "{ids:?}");
}

#[test]
fn what_is_no_card_is_refused() {
    for name in [
        "Microsoft Basic Render Driver",
        "SwiftShader Device (Subzero)",
    ] {
        let read = reading_of("Google", name, "(0x0000008C)");
        assert!(
            record(read, &computer("desktop", name, 0)).is_err(),
            "{name}"
        );
    }
    let none: GpuReading = serde_json::from_str(r#"{"webgl": null}"#).expect("an answer");
    assert!(record(none, &computer("desktop", GEFORCE, 5966)).is_err());
}
