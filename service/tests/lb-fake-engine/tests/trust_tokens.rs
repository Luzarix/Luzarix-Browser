//! The keys of Private State Tokens through the service, without a download (the list is put into the data folder by
//! hand): a host finds the newest list in its own folder, and only that.

mod support;

use std::path::Path;
use std::time::Duration;

use serde_json::json;
use support::{client, service, wait_states};

fn put_keys(root: &Path, version: &str) {
    let folder = root.join(version);
    std::fs::create_dir_all(&folder).expect("the folder of the keys");
    let manifest = json!({"name": "trustToken", "version": version}).to_string();
    std::fs::write(folder.join("manifest.json"), manifest).expect("manifest");
    std::fs::write(folder.join("keys.json"), "{}").expect("keys");
}

#[tokio::test(flavor = "multi_thread")]
async fn hosts_get_the_newest_keys() {
    let (service, server) = service("trust-tokens");
    put_keys(&service.layout.trust_tokens(), "2026.9.30.1");
    put_keys(&service.layout.trust_tokens(), "2026.10.12.1");
    let mut events = client(&server, &["profile.state"]).await;
    let mut calls = client(&server, &[]).await;
    let created = calls
        .call(1, "profiles.create", json!({"meta": {"name": "T"}}))
        .await;
    assert!(created.get("result").is_some(), "{created}");
    let id = service.profiles.resolve("T").expect("id");
    let placed = service
        .layout
        .host_data(&id)
        .join("TrustTokenKeyCommitments");
    put_keys(&placed, "2026.9.30.1");
    let started = calls
        .call(2, "profiles.start", json!({"profile": "T"}))
        .await;
    assert_eq!(started["result"]["status"], "starting", "{started}");
    wait_states(&mut events, "running", 1, Duration::from_secs(30)).await;
    let versions: Vec<String> = std::fs::read_dir(&placed)
        .expect("the host's keys")
        .flatten()
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .collect();
    assert_eq!(versions, ["2026.10.12.1"]);
    assert!(placed.join("2026.10.12.1/keys.json").is_file());
    let stopped = calls
        .call(3, "profiles.stop", json!({"profile": "T"}))
        .await;
    assert_eq!(stopped["result"]["status"], "stopped", "{stopped}");
}
