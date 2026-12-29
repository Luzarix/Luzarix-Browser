//! `lbctl` against a real `lbd` (started by `lbctl` itself) running fake-engine hosts: profiles end to end, a second
//! `lbd` exits, a killed `lbd` leaves no engine host behind. `lbd` and `lbctl` come from `cargo build --workspace`.

mod support;

use std::process::Command;
use std::time::Duration;

use support::command_line::{Environment, sibling};

fn alive(pid: u32) -> bool {
    if cfg!(windows) {
        let filter = format!("PID eq {pid}");
        let output = Command::new("tasklist")
            .args(["/FI", &filter, "/NH", "/FO", "CSV"])
            .output()
            .expect("tasklist");
        String::from_utf8_lossy(&output.stdout).contains(&format!("\"{pid}\""))
    } else {
        Command::new("kill")
            .args(["-0", &pid.to_string()])
            .output()
            .is_ok_and(|o| o.status.success())
    }
}

fn kill(pid: u32) {
    let status = if cfg!(windows) {
        Command::new("taskkill")
            .args(["/F", "/PID", &pid.to_string()])
            .output()
    } else {
        Command::new("kill").args(["-9", &pid.to_string()]).output()
    };
    assert!(status.is_ok_and(|o| o.status.success()), "kills {pid}");
}

/// Neither a question nor a mistyped argument starts a service in the user's data folder or a server that waits.
#[test]
fn programs_without_arguments_only_say_what_they_are() {
    let env = Environment::new("usage", 30);
    for name in ["lbd", "lb-mcp"] {
        let help = env.run(&sibling(name), &["--help"]);
        assert!(help.status.success(), "{name}");
        assert!(String::from_utf8_lossy(&help.stdout).contains("takes no arguments"));
        assert!(!env.run(&sibling(name), &["--port"]).status.success());
    }
}

#[test]
fn profiles_over_the_command_line() {
    let env = Environment::new("profiles", 30);
    let created = env.lbctl(&["profiles", "create", "Shop-EU-014", "--tag", "eu"]);
    assert_eq!(created["profile"]["name"], "Shop-EU-014");
    let second = env.run(&sibling("lbd"), &[]);
    assert!(second.status.success(), "a second lbd exits quietly");
    assert!(String::from_utf8_lossy(&second.stderr).contains("another copy"));
    env.start_and_wait("Shop-EU-014");
    assert_eq!(
        env.lbctl(&["profiles", "list", "--state", "running"])["total"],
        1
    );
    assert_eq!(
        env.lbctl(&["profiles", "stop", "Shop-EU-014"])["status"],
        "stopped"
    );
    assert_eq!(env.lbctl(&["profiles", "list"])["total"], 1);
    env.lbctl(&["service", "shutdown"]);
}

/// What a script needs to hand a profile to Playwright: one command that ends when the profile runs, one address.
#[test]
fn a_start_that_waits_and_the_address_for_other_tools() {
    let env = Environment::new("waits", 30);
    env.lbctl(&["profiles", "create", "Shop"]);
    let started = env.lbctl(&["profiles", "start", "Shop", "--wait"]);
    assert_eq!(started["status"], "running");
    let printed = env.run(&sibling("lbctl"), &["profiles", "cdp", "Shop"]);
    let address = String::from_utf8_lossy(&printed.stdout).trim().to_string();
    assert!(address.starts_with("ws://127.0.0.1:"), "{address}");
    env.lbctl(&["profiles", "cdp", "Shop", "--off"]);
    let again = env.run(&sibling("lbctl"), &["profiles", "start", "Shop", "--wait"]);
    assert!(!again.status.success(), "a profile runs once");
    env.lbctl(&["profiles", "stop", "Shop"]);
    env.lbctl(&["service", "shutdown"]);
}

#[test]
fn a_killed_service_leaves_no_engine_hosts() {
    let env = Environment::new("killed", 30);
    env.lbctl(&["profiles", "create", "A"]);
    env.lbctl(&["profiles", "create", "B"]);
    env.start_and_wait("A");
    env.start_and_wait("B");
    let hosts = env.host_pids();
    assert_eq!(hosts.len(), 2, "one host per running profile");
    let service: u32 = std::fs::read_to_string(env.data.join("lbd.pid"))
        .expect("pid file")
        .trim()
        .parse()
        .expect("pid");
    kill(service);
    let mut left = hosts.clone();
    for _ in 0..50 {
        left.retain(|pid| alive(*pid));
        if left.is_empty() {
            break;
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    assert!(left.is_empty(), "hosts outlived the service: {left:?}");
    let restarted = env.lbctl(&["profiles", "get", "A"]);
    assert_ne!(
        restarted["status"], "running",
        "a new service does not report the dead host as running"
    );
    env.lbctl(&["service", "shutdown"]);
}

#[test]
fn the_service_exits_after_the_quiet_period() {
    let env = Environment::new("quiet", 1);
    assert_eq!(env.lbctl(&["service", "info"])["running"], 0);
    let pid_file = env.data.join("lbd.pid");
    assert!(
        pid_file.exists(),
        "the started service wrote its process id"
    );
    for _ in 0..100 {
        if !pid_file.exists() {
            return;
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    panic!("the service still runs after the quiet period");
}

#[test]
fn a_generated_profile_fits_its_country_and_validates() {
    let env = Environment::new("fingerprint", 30);
    let created = env.lbctl(&[
        "profiles",
        "create",
        "Berlin",
        "--os",
        "windows",
        "--country",
        "DE",
    ]);
    let device = &created["profile"]["device"];
    assert_eq!(
        device["fonts"],
        serde_json::json!({"set": "windows-11/de-DE", "version": 1})
    );
    let file = env.data.join("berlin-device.json");
    std::fs::write(&file, serde_json::to_vec(device).expect("json")).expect("write");
    let report = env.lbctl(&[
        "fingerprint",
        "validate",
        &file.to_string_lossy(),
        "--exit-country",
        "DE",
    ]);
    let errors: Vec<_> = report["findings"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|f| f["level"] == "error")
        .collect();
    assert!(errors.is_empty(), "{report}");
    let gpus = env.lbctl(&["fingerprint", "catalog", "--kind", "gpu"]);
    assert!(
        gpus["sets"].as_array().is_some_and(|s| s
            .iter()
            .any(|g| g["title"] == "NVIDIA GeForce GTX 1660, Direct3D 11")),
        "{gpus}"
    );
    assert!(
        gpus["sets"]
            .as_array()
            .is_some_and(|s| s.iter().any(|g| g["set"] == device["gpu"])),
        "the profile's card is one of the catalogue's: {}",
        device["gpu"]
    );
    env.lbctl(&["service", "shutdown"]);
}
