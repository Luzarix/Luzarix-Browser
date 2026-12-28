//! The model of this computer (Windows) validates: real OS values, the catalogue's GPU set of its adapter.

use lb_catalog::builtin;
use lb_generator::like_host;
use lb_profile_schema::Seed;
use lb_profile_schema::validation::Level;

#[test]
fn this_computer_makes_a_valid_model() {
    let facts = lb_platform::host::facts();
    if facts.os != "windows" {
        eprintln!("skipped: like-host is Windows-only for now");
        return;
    }
    assert!(
        facts.cores >= 1 && facts.memory_gb >= 1 && !facts.screens.is_empty(),
        "{facts:?}"
    );
    let catalog = builtin::catalog().expect("catalogue");
    let model = match like_host(&facts, catalog, &Seed::from_bytes([3; 32])) {
        Ok(model) => model,
        // A computer without a card, or with one the service has to read first.
        Err(problem) if problem.0.contains("graphics card") || problem.0.contains("reads it") => {
            eprintln!("skipped: {problem}");
            return;
        }
        Err(problem) => panic!("{problem}"),
    };
    assert_eq!(u32::from(model.device.cpu.cores), u32::from(facts.cores));
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../../../docs/reference/examples/profile-windows11-desktop.json");
    let mut profile: serde_json::Value =
        serde_json::from_slice(&std::fs::read(path).expect("example")).expect("json");
    profile["device"] = serde_json::to_value(&model.device).expect("device");
    let profile: lb_profile_schema::Profile = serde_json::from_value(profile).expect("profile");
    let host_os = Some(lb_profile_schema::device::os::OsName::Windows);
    let report = lb_validator::validate(&lb_validator::Context {
        profile: &profile,
        state: None,
        catalog,
        host_os,
        host: Some(&facts),
        twins: Default::default(),
    });
    let errors: Vec<_> = report
        .findings
        .iter()
        .filter(|f| f.level == Level::Error)
        .collect();
    assert!(errors.is_empty(), "{errors:?}");
    eprintln!(
        "like-host score {} with {} findings",
        report.score,
        report.findings.len()
    );
}
