//! Every rule: the example profile passes it, a profile broken the way the rule describes fails it. Plus the score,
//! the order of findings and the message texts.

use std::path::Path;

use lb_catalog::{Catalog, builtin};
use lb_platform::host::{HostFacts, HostGpu};
use lb_profile_schema::device::os::OsName;
use lb_profile_schema::validation::ValidationReport;
use lb_profile_schema::{Profile, ProfileState};
use lb_validator::{Context, rules, validate};
use serde_json::{Value, json};

fn examples() -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../../docs/examples")
}

fn read(name: &str) -> Value {
    serde_json::from_slice(&std::fs::read(examples().join(name)).expect("example")).expect("json")
}

fn catalogue() -> Catalog {
    let mut files: Vec<(&str, &str)> = builtin::FILES.to_vec();
    files.push(("test/sets.json", include_str!("fixtures/sets.json")));
    files.push(("test/gpus.json", include_str!("fixtures/gpus.json")));
    files.push(("test/voices.json", include_str!("fixtures/voices.json")));
    Catalog::from_files(files).expect("catalogue")
}

/// The example profile, on a font set the catalogue has.
fn profile() -> Value {
    let mut profile = read("profile-windows11-desktop.json");
    profile["device"]["fonts"] = json!({"set": "windows-11/en-US", "version": 1});
    profile
}

fn mac(profile: &mut Value) {
    profile["device"]["os"] = json!({"name": "macos", "version": "15", "build": "15.7.0", "arch": "arm64", "bitness": 64});
    profile["device"]["cpu"]["cores"] = json!(10);
    profile["device"]["gpu"] = json!({"set": "test-apple-m3-metal-macos15", "version": 1});
    profile["device"]["fonts"] = json!({"set": "macos-15/en-US", "version": 1});
    profile["device"]["voices"] = json!({"set": "macos-15/en-US", "version": 1});
    profile["device"]["screens"][0]["dpr"] = json!(2);
    profile["device"]["window"]["frame"] = json!("macos");
}

struct Case {
    profile: Value,
    state: Value,
    host: Option<OsName>,
    facts: HostFacts,
}

fn windows_pc() -> HostFacts {
    HostFacts {
        os: "windows",
        arch: "x86_64",
        cores: 8,
        gpus: vec![HostGpu::new("NVIDIA GeForce RTX 3060", Some(12288))],
        ..Default::default()
    }
}

fn case() -> Case {
    Case {
        profile: profile(),
        state: read("profile-state-windows11-desktop.json"),
        host: None,
        facts: windows_pc(),
    }
}

fn findings_of(case: &Case, catalog: &Catalog, rule: &str) -> usize {
    let profile: Profile = serde_json::from_value(case.profile.clone()).expect("lbp/1 profile");
    let state: ProfileState = serde_json::from_value(case.state.clone()).expect("lbp-state/1");
    let context = Context {
        profile: &profile,
        state: Some(&state),
        catalog,
        host_os: case.host,
        host: Some(&case.facts),
    };
    validate(&context)
        .findings
        .iter()
        .filter(|f| f.rule.0 == rule)
        .count()
}

type Breaker = fn(&mut Case);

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

fn broken() -> Vec<(&'static str, Breaker)> {
    let mut cases = broken_os_sets();
    cases.extend::<Vec<(&'static str, Breaker)>>(vec![
        ("catalog.references_exist", |c| {
            c.profile["device"]["gpu"]["set"] = json!("no-such-gpu")
        }),
        ("memory.plausible_for_cores", |c| {
            c.profile["device"]["memory_gb"] = json!(2);
            c.profile["device"]["cpu"]["cores"] = json!(16);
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
        ("network.webrtc_needs_udp", |c| {
            c.profile["network"]["webrtc"] = json!("proxy_udp");
            c.state["resolved"]["exit"]["udp"] = json!(false);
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

#[test]
fn every_rule_passes_the_example_and_fails_its_breakage() {
    let catalog = catalogue();
    let cases = broken();
    assert_eq!(
        cases.len(),
        rules::all().len(),
        "a test case for every rule"
    );
    let base = case();
    for (rule, breaker) in cases {
        assert_eq!(
            findings_of(&base, &catalog, rule),
            0,
            "{rule}: the example passes"
        );
        let mut bad = case();
        breaker(&mut bad);
        assert!(
            findings_of(&bad, &catalog, rule) > 0,
            "{rule}: the breakage is found"
        );
    }
}

#[test]
fn a_coherent_mac_passes_every_rule() {
    let catalog = catalogue();
    let mut mac_case = case();
    mac(&mut mac_case.profile);
    mac_case.host = Some(OsName::Macos);
    mac_case.facts = HostFacts {
        os: "macos",
        arch: "arm64",
        cores: 10,
        gpus: vec![HostGpu::new("Apple M3", None)],
        ..Default::default()
    };
    for rule in rules::all() {
        assert_eq!(
            findings_of(&mac_case, &catalog, &rule.rule().id.0),
            0,
            "{}",
            rule.rule().id.0
        );
    }
}

/// The report on a profile alone: no state, no host.
fn report_of(profile: Value, catalog: &Catalog) -> ValidationReport {
    let profile: Profile = serde_json::from_value(profile).expect("profile");
    validate(&Context {
        profile: &profile,
        state: None,
        catalog,
        host_os: None,
        host: None,
    })
}

#[test]
fn the_report_scores_and_orders_findings() {
    let catalog = catalogue();
    let mut bad = case();
    bad.profile["device"]["gpu"]["set"] = json!("no-such-gpu");
    bad.profile["device"]["screens"][0]["dpr"] = json!(1.33);
    let report = report_of(bad.profile, &catalog);
    assert_eq!(report.score, 100 - 25 - 8);
    assert_eq!(
        report.findings[0].rule.0, "catalog.references_exist",
        "errors first"
    );
    assert_eq!(report_of(profile(), &catalog).score, 100);
}

#[test]
fn every_message_key_has_english_and_russian_text() {
    let en: Value = serde_json::from_str(include_str!("../messages/en.json")).expect("en");
    let ru: Value = serde_json::from_str(include_str!("../messages/ru.json")).expect("ru");
    for rule in rules::all() {
        let key = rule.rule().message_key.0;
        assert!(en.get(&key).is_some() && ru.get(&key).is_some(), "{key}");
    }
    assert_eq!(en.as_object().map(|o| o.len()), Some(rules::all().len()));
    assert_eq!(ru.as_object().map(|o| o.len()), Some(rules::all().len()));
}
