//! `lbctl` against a real `lbd` (started by `lbctl` itself) running fake-engine hosts: profiles end to end, a second
//! `lbd` exits, a killed `lbd` leaves no engine host behind. `lbd` and `lbctl` come from `cargo build --workspace`.

use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::time::Duration;

fn sibling(name: &str) -> PathBuf {
    let exe = format!("{name}{}", std::env::consts::EXE_SUFFIX);
    let path = Path::new(env!("CARGO_BIN_EXE_lb-fake-engine")).with_file_name(exe);
    assert!(
        path.exists(),
        "{} is missing: run `cargo build --workspace` first",
        path.display()
    );
    path
}

struct Environment {
    data: PathBuf,
    vars: Vec<(String, String)>,
}

impl Environment {
    fn new(name: &str, quiet_seconds: u32) -> Environment {
        let id = std::process::id();
        let data = std::env::temp_dir().join(format!("lb-command-line-{name}-{id}"));
        let _ = std::fs::remove_dir_all(&data);
        let vars = vec![
            ("LB_DATA_DIR".into(), data.to_string_lossy().into_owned()),
            (
                "LB_API_ENDPOINT".into(),
                endpoint(&format!("lb-command-line-{name}-{id}"), &data),
            ),
            (
                "LB_LBD".into(),
                sibling("lbd").to_string_lossy().into_owned(),
            ),
            (
                "LB_ENGINE_EXECUTABLE".into(),
                env!("CARGO_BIN_EXE_lb-fake-engine").into(),
            ),
            ("LB_QUIET_SECONDS".into(), quiet_seconds.to_string()),
            (lb_service::runtime::geo::OFFLINE.into(), "1".into()),
        ];
        Environment { data, vars }
    }

    fn run(&self, program: &Path, args: &[&str]) -> Output {
        Command::new(program)
            .args(args)
            .envs(self.vars.iter().cloned())
            .output()
            .expect("runs")
    }

    fn lbctl(&self, args: &[&str]) -> serde_json::Value {
        let mut all = vec!["--json"];
        all.extend_from_slice(args);
        let output = self.run(&sibling("lbctl"), &all);
        assert!(
            output.status.success(),
            "lbctl {args:?}: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        serde_json::from_slice(&output.stdout).expect("json")
    }

    fn start_and_wait(&self, profile: &str) {
        assert_eq!(
            self.lbctl(&["profiles", "start", profile])["status"],
            "starting"
        );
        for _ in 0..100 {
            if self.lbctl(&["profiles", "get", profile])["status"] == "running" {
                return;
            }
            std::thread::sleep(Duration::from_millis(100));
        }
        panic!("{profile} did not reach running");
    }

    fn host_pids(&self) -> Vec<u32> {
        let entries = std::fs::read_dir(self.data.join("hosts"))
            .into_iter()
            .flatten()
            .filter_map(Result::ok);
        let files = entries.filter_map(|entry| std::fs::read(entry.path()).ok());
        let values =
            files.filter_map(|bytes| serde_json::from_slice::<serde_json::Value>(&bytes).ok());
        values
            .filter_map(|value| {
                value["pid"]
                    .as_u64()
                    .and_then(|pid| u32::try_from(pid).ok())
            })
            .collect()
    }
}

fn endpoint(name: &str, data: &Path) -> String {
    if cfg!(windows) {
        format!(r"\\.\pipe\{name}")
    } else {
        data.join("api.sock").to_string_lossy().into_owned()
    }
}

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
    assert_eq!(device["gpu"]["set"], "nvidia-geforce-gtx-1660-d3d11-win11");
    assert_eq!(device["gpu"]["version"], 1);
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
    env.lbctl(&["service", "shutdown"]);
}
