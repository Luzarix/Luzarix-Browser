use lb_platform::host::HostGpu;

use super::*;

fn computer(names: &[&str]) -> Vec<(String, Option<u32>)> {
    cards(&HostFacts {
        gpus: names.iter().map(|name| HostGpu::new(name, None)).collect(),
        ..Default::default()
    })
}

#[test]
fn only_a_card_recorded_in_chrome_needs_no_reading() {
    let catalog = lb_catalog::builtin::catalog().expect("the built-in catalogue");
    let known = |names: &[&str]| recorded(catalog, &computer(names), "159");
    let own = "NVIDIA GeForce GTX 1660";
    assert!(known(&[own]));
    let of_newer = recorded(catalog, &computer(&[own]), "160");
    assert!(!of_newer, "another Chrome may answer differently");
    assert!(known(&[own, "Microsoft Basic Display Adapter"]));
    assert!(
        !known(&["NVIDIA GeForce GTX 1650"]),
        "a sister is only derived"
    );
    assert!(
        !known(&[own, "Intel(R) UHD Graphics 630"]),
        "which one draws?"
    );
    assert!(!known(&["AMD Radeon(TM) R3 Graphics"]));
}

#[test]
fn a_computer_without_a_card_has_nothing_to_read() {
    assert!(computer(&["Microsoft Basic Display Adapter"]).is_empty());
}
