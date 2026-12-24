//! Remote access of a real `lbd` over the command line: turned on with the settings, the service stays past its quiet
//! period while it listens, and ends after it once access is off; its log never holds the token. `lbd` and `lbctl`
//! come from `cargo build --workspace`. Windows only: the token is protected with DPAPI.

#![cfg(windows)]

mod support;

use std::net::{SocketAddr, TcpStream};
use std::path::Path;
use std::time::{Duration, Instant};

use serde_json::{Value, json};
use support::command_line::Environment;

const QUIET_SECONDS: u32 = 2;

/// Replaces `remote_access` in the settings, as a user does with a file.
fn set(env: &Environment, access: Value) {
    let mut settings = env.lbctl(&["service", "settings"]);
    settings["remote_access"] = access;
    let file = env.data.join("settings-to-set.json");
    std::fs::write(&file, settings.to_string()).expect("write");
    let stored = env.lbctl(&["service", "settings", "--set", &file.to_string_lossy()]);
    assert_eq!(stored["remote_access"], settings["remote_access"]);
}

fn logs(folder: &Path) -> String {
    let files = std::fs::read_dir(folder).expect("logs");
    files
        .map(|entry| std::fs::read_to_string(entry.expect("entry").path()).expect("log"))
        .collect()
}

#[test]
fn the_service_stays_while_it_listens_to_the_network() {
    let env = Environment::new("remote-access", QUIET_SECONDS);
    set(&env, json!({"enabled": true, "all_interfaces": false}));
    let status = env.lbctl(&["service", "remote-access"]);
    let port = status["listening"]["port"].as_u64().expect("port");
    let address = SocketAddr::from(([127, 0, 0, 1], u16::try_from(port).expect("port")));
    let first = env.lbctl(&["service", "token"])["token"].clone();
    let second = env.lbctl(&["service", "token", "--replace"])["token"].clone();
    assert_ne!(first, second);
    std::thread::sleep(Duration::from_secs(u64::from(QUIET_SECONDS) + 2));
    assert!(TcpStream::connect(address).is_ok(), "the service is gone");
    let log = logs(&env.data.join("logs"));
    assert!(log.contains("listening to the network"), "{log}");
    for token in [first, second] {
        assert!(!log.contains(token.as_str().expect("token")));
    }
    set(&env, json!({"enabled": false, "all_interfaces": false}));
    let pid = env.data.join("lbd.pid");
    let deadline = Instant::now() + Duration::from_secs(20);
    while pid.exists() {
        assert!(Instant::now() < deadline, "the service did not end");
        std::thread::sleep(Duration::from_millis(100));
    }
}
