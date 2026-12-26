//! Graphics in a processor come with its number of logical processors, on whatever computer the profile is made
//! (ADR 0017).

mod support;

use std::collections::{BTreeMap, BTreeSet};

use lb_api::methods::fingerprint::generate::FingerprintRequest;
use lb_catalog::family::card_of;
use lb_generator::generate;
use lb_platform::host::{HostFacts, HostGpu};
use support::{seed, with_own};

/// The cards of 500 profiles on a laptop with the graphics `name (number)` and this many logical processors, each with
/// the numbers its profiles have.
fn on_a_laptop(name: &str, number: &str, cores: u16) -> BTreeMap<String, BTreeSet<u16>> {
    let catalog = with_own(&format!("Intel, {name} ({number})"), "laptop", 128);
    let host = HostFacts {
        os: "windows",
        cores,
        memory_gb: 16,
        gpus: vec![HostGpu::new(name, Some(128))],
        ..Default::default()
    };
    let mut seen: BTreeMap<String, BTreeSet<u16>> = BTreeMap::new();
    for n in 0..500 {
        let request = FingerprintRequest::default();
        let model = generate(&request, &seed(n), &catalog, false, Some(&host)).expect("model");
        let set = catalog.gpu(&model.device.gpu).expect("a GPU set");
        let (family, card) = card_of(&catalog.gpu_cards, set).expect("a listed card");
        assert_eq!(family.id.0, "intel/gen-12lp", "{}", card.name);
        let chip = card.chip.as_ref().expect("a part of a processor");
        let claimed = model.device.cpu.cores;
        assert!(claimed <= cores, "{} with {claimed}", card.device_id);
        assert!(
            chip.cores.contains(&claimed),
            "{} with {claimed}",
            card.device_id
        );
        assert!(
            model.device.memory_gb.0 >= chip.least_memory_gb,
            "{}",
            card.name
        );
        seen.entry(card.device_id.clone())
            .or_default()
            .insert(claimed);
    }
    seen
}

#[test]
fn a_laptop_of_twelve_threads_can_be_many_others() {
    let seen = on_a_laptop("Intel(R) Iris(R) Xe Graphics", "0x000046A8", 12);
    assert!(seen.len() >= 8, "{seen:?}");
    assert_eq!(seen["0x46A8"], BTreeSet::from([12]));
    assert_eq!(seen["0x9A49"], BTreeSet::from([8]));
    // Processors with these begin at 16.
    for larger in ["0x46A6", "0xA7A0", "0x4680"] {
        assert!(!seen.contains_key(larger), "{seen:?}");
    }
}

#[test]
fn a_laptop_of_eight_threads_claims_no_processor_of_twelve() {
    let seen = on_a_laptop("Intel(R) Iris(R) Xe Graphics", "0x00009A49", 8);
    assert!(seen.len() >= 4, "{seen:?}");
    assert!(!seen.contains_key("0x46A8"), "{seen:?}");
}
