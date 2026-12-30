//! What breaks each rule: the good profile, changed the way the rule describes.

use lb_platform::host::HostFacts;
use lb_profile_schema::device::look::Twins;
use lb_profile_schema::device::os::OsName;
use serde_json::{Value, json};

/// A profile with what is known around it.
pub(crate) struct Case {
    pub(crate) profile: Value,
    pub(crate) state: Value,
    pub(crate) host: Option<OsName>,
    pub(crate) facts: HostFacts,
    pub(crate) twins: Twins,
}

/// Makes the profile one of a Mac.
pub(crate) fn mac(profile: &mut Value) {
    profile["device"]["os"] = json!({"name": "macos", "version": "15", "build": "15.7.0", "arch": "arm64", "bitness": 64});
    profile["device"]["cpu"]["cores"] = json!(10);
    profile["device"]["gpu"] = json!({"set": "test-apple-m3-metal-macos15", "version": 1});
    profile["device"]["fonts"] = json!({"set": "macos-15/en-US", "version": 1});
    profile["device"]["voices"] = json!({"set": "macos-15/en-US", "version": 1});
    profile["device"]["screens"][0]["dpr"] = json!(2);
    profile["device"]["window"]["frame"] = json!("macos");
}

/// Breaks a good profile the way one rule describes.
pub(crate) type Breaker = fn(&mut Case);

/// Breakages that make the profile a (broken) Mac.
fn broken_os_sets() -> Vec<(&'static str, Breaker)> {
    vec![
        ("gpu.set_matches_os", |c| {
            mac(&mut c.profile);
            c.profile["device"]["gpu"] =
                json!({"set": "nvidia-rtx-3060-d3d11-win11", "version": 1});
        }),
        ("gpu.angle_backend_matches_os", |c| {
            mac(&mut c.profile);
            c.profile["device"]["gpu"] =
                json!({"set": "nvidia-rtx-3060-d3d11-win11", "version": 1});
        }),
        ("gpu.draws_like_host", |c| {
            c.profile["device"]["gpu"] =
                json!({"set": "nvidia-geforce-rtx-2080-1e87-d3d11-win11", "version": 1});
            c.facts.gpus[0].name = "NVIDIA GeForce GTX 1660".into();
        }),
        ("gpu.drawn_by_a_card", |c| {
            c.facts.gpus[0].name = "Microsoft Basic Render Driver".into();
        }),
        ("gpu.sold_together", |c| {
            c.profile["device"]["gpu"] =
                json!({"set": "nvidia-geforce-gtx-1650-1f82-d3d11-win11", "version": 1});
            c.profile["device"]["cpu"]["cores"] = json!(2);
        }),
        ("gpu.driver_filtering_matches_gpu", |c| {
            mac(&mut c.profile);
            c.profile["device"]["graphics_driver"] = json!({"anisotropic_filtering": "x16"});
        }),
        ("cpu.apple_core_counts", |c| {
            mac(&mut c.profile);
            c.profile["device"]["cpu"]["cores"] = json!(9);
        }),
        ("fonts.set_matches_os", |c| {
            mac(&mut c.profile);
            c.profile["device"]["fonts"] = json!({"set": "windows-11/en-US", "version": 1});
        }),
        ("voices.set_matches_os", |c| {
            mac(&mut c.profile);
            c.profile["device"]["voices"] = json!({"set": "windows-11/en-US", "version": 1});
        }),
    ]
}

fn through_tor(profile: &mut Value) {
    profile["network"]["proxy"] = Value::Null;
    profile["network"]["tor"] = json!({});
}

/// Breakages of the way to the internet.
fn broken_network() -> Vec<(&'static str, Breaker)> {
    vec![
        ("network.webrtc_needs_udp", |c| {
            c.profile["network"]["webrtc"] = json!("proxy_udp");
            c.state["resolved"]["exit"]["udp"] = json!(false);
        }),
        ("network.tor_without_udp", |c| {
            through_tor(&mut c.profile);
            c.profile["network"]["webrtc"] = json!("proxy_udp");
        }),
        ("network.tor_is_recognised", |c| through_tor(&mut c.profile)),
    ]
}

/// The rules that hold a profile against the other profiles.
fn broken_company() -> Vec<(&'static str, Breaker)> {
    vec![
        ("device.one_of_a_kind", |c| c.twins.anywhere = 1),
        ("network.one_computer_an_address", |c| {
            c.twins.at_one_address = 1;
        }),
    ]
}

/// Every rule with its breakage.
pub(crate) fn broken() -> Vec<(&'static str, Breaker)> {
    let mut cases = broken_os_sets();
    cases.extend(broken_network());
    cases.extend(broken_company());
    cases.extend::<Vec<(&'static str, Breaker)>>(vec![
        ("catalog.references_exist", |c| {
            c.profile["device"]["gpu"]["set"] = json!("no-such-gpu")
        }),
        ("memory.plausible_for_cores", |c| {
            c.profile["device"]["memory_gb"] = json!(2);
            c.profile["device"]["cpu"]["cores"] = json!(16);
        }),
        ("memory.enough_for_os", |c| {
            c.profile["device"]["memory_gb"] = json!(2)
        }),
        ("hardware.memory_within_host", |c| c.facts.memory_gb = 4),
        ("screen.color_depth_fits_hdr", |c| {
            c.profile["device"]["screens"][0]["color_depth"] = json!(30)
        }),
        ("screen.size_of_a_monitor", |c| {
            c.profile["device"]["screens"][0]["width"] = json!(1440);
            c.profile["device"]["screens"][0]["height"] = json!(900);
            c.profile["device"]["screens"][0]["dpr"] = json!(2);
        }),
        ("screen.dpr_typical_for_os", |c| {
            c.profile["device"]["screens"][0]["dpr"] = json!(1.33)
        }),
        ("os.build_matches_version", |c| {
            c.profile["device"]["os"]["build"] = json!("19045")
        }),
        ("locale.matches_exit_country", |c| {
            c.profile["locale"]["languages"] = json!(["fr-FR", "fr"])
        }),
        ("window.fits_screen", |c| {
            c.profile["device"]["window"]["width"] = json!(2000)
        }),
        ("os.foreign_os", |c| c.host = Some(OsName::Macos)),
        ("hardware.within_host", |c| {
            c.profile["device"]["cpu"]["cores"] = json!(12)
        }),
        ("hardware.gpu_memory_within_host", |c| {
            c.facts.gpus[0].memory_mb = Some(6144)
        }),
        ("device.battery_matches_screen", |c| {
            c.profile["device"]["battery"] = json!({"level_percent": 80, "charging": true})
        }),
    ]);
    cases
}
