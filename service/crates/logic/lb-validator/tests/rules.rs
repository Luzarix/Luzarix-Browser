//! Every rule: the example profile passes it, a profile broken the way the rule describes fails it. Plus the score,
//! the order of findings.

mod breakages;

use std::path::Path;

use breakages::{Case, broken, mac};
use lb_catalog::records::Origin;
use lb_catalog::{Catalog, builtin};
use lb_platform::host::{HostFacts, HostGpu};
use lb_profile_schema::device::os::OsName;
use lb_profile_schema::validation::ValidationReport;
use lb_profile_schema::{Profile, ProfileState};
use lb_validator::{Context, rules, validate};
use serde_json::{Value, json};

fn examples() -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../../docs/reference/examples")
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
        twins: Default::default(),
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
        twins: case.twins,
    };
    validate(&context)
        .findings
        .iter()
        .filter(|f| f.rule.0 == rule)
        .count()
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
        twins: Default::default(),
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
fn graphics_of_the_processor_come_with_its_threads() {
    let mut catalog = catalogue();
    let mut set = catalog.gpu_sets[0].clone();
    set.id.0 = "this-computer/own-1a2b3c4d".into();
    set.source.origin = Origin::ThisComputer;
    set.unmasked_renderer =
        "ANGLE (AMD, AMD Radeon(TM) Graphics (0x00001638) Direct3D11 vs_5_0 ps_5_0, D3D11)".into();
    let own = set.reference();
    catalog.gpu_sets.push(set);
    catalog.own = Some(own.clone());
    let mut case = case();
    case.host = Some(OsName::Windows);
    case.facts.gpus = vec![HostGpu::new("AMD Radeon(TM) Graphics", Some(512))];
    case.facts.cores = 12;
    case.profile["device"]["gpu"] = json!(own);
    case.profile["device"]["cpu"]["cores"] = json!(12);
    assert_eq!(findings_of(&case, &catalog, "gpu.sold_together"), 0);
    case.profile["device"]["cpu"]["cores"] = json!(8);
    assert_eq!(findings_of(&case, &catalog, "gpu.sold_together"), 1);
}
