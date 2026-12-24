//! `lbctl` against a real `lbd` (started by `lbctl` itself) running fake-engine hosts: an own data folder and API
//! endpoint per test, `lbd` and `lbctl` from `cargo build --workspace`.

use std::path::{Path, PathBuf};
use std::process::{Child, Command, Output, Stdio};
use std::time::Duration;

/// A binary built next to the fake engine (`lbd`, `lbctl`).
pub fn sibling(name: &str) -> PathBuf {
    let exe = format!("{name}{}", std::env::consts::EXE_SUFFIX);
    let path = Path::new(env!("CARGO_BIN_EXE_lb-fake-engine")).with_file_name(exe);
    assert!(
        path.exists(),
        "{} is missing: run `cargo build --workspace` first",
        path.display()
    );
    path
}

/// The data folder and environment of one test's `lbd`.
pub struct Environment {
    pub data: PathBuf,
    pub vars: Vec<(String, String)>,
}

impl Environment {
    pub fn new(name: &str, quiet_seconds: u32) -> Environment {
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

    pub fn run(&self, program: &Path, args: &[&str]) -> Output {
        Command::new(program)
            .args(args)
            .envs(self.vars.iter().cloned())
            .output()
            .expect("runs")
    }

    pub fn lbctl(&self, args: &[&str]) -> serde_json::Value {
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

    /// An `lbctl` that stays until it is ended, and the answer it printed.
    pub fn lbctl_staying(&self, args: &[&str]) -> (Child, serde_json::Value) {
        let mut child = Command::new(sibling("lbctl"))
            .arg("--json")
            .args(args)
            .envs(self.vars.iter().cloned())
            .stdout(Stdio::piped())
            .spawn()
            .expect("runs");
        let printed = child.stdout.take().expect("its output");
        let mut answers = serde_json::Deserializer::from_reader(printed).into_iter();
        let answer = answers.next().expect("an answer").expect("json");
        (child, answer)
    }

    pub fn start_and_wait(&self, profile: &str) {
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

    pub fn host_pids(&self) -> Vec<u32> {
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

impl Drop for Environment {
    /// A test that failed half way leaves no `lbd` or engine host behind (a clean end has already stopped them). A
    /// process is ended only when its image is still ours, so a reused pid is never hit. Windows only.
    fn drop(&mut self) {
        if !cfg!(windows) {
            return;
        }
        let lbd = std::fs::read_to_string(self.data.join("lbd.pid"))
            .ok()
            .and_then(|text| text.trim().parse::<u32>().ok());
        let processes = lbd.map(|pid| (pid, "lbd.exe")).into_iter().chain(
            self.host_pids()
                .into_iter()
                .map(|pid| (pid, "lb-fake-engine.exe")),
        );
        for (pid, image) in processes {
            let (by_pid, by_image) = (format!("PID eq {pid}"), format!("IMAGENAME eq {image}"));
            let _ = Command::new("taskkill")
                .args(["/F", "/FI", &by_pid, "/FI", &by_image])
                .output();
        }
    }
}

fn endpoint(name: &str, data: &Path) -> String {
    if cfg!(windows) {
        format!(r"\\.\pipe\{name}")
    } else {
        data.join("api.sock").to_string_lossy().into_owned()
    }
}
