//! The lists every Chrome gets between its versions, through the service, without a download (they are put into the
//! data folder by hand): a host finds the newest of each in its own folder, and only that.

mod support;

use std::path::Path;
use std::time::Duration;

use serde_json::json;
use support::{client, service, wait_states};

/// Two of the lists and the file the engine reads of each.
const LISTS: [(&str, &str); 2] = [
    ("PKIMetadata", "kp_pinslist.pb"),
    ("TrustTokenKeyCommitments", "keys.json"),
];

fn put_list(root: &Path, version: &str, file: &str) {
    let folder = root.join(version);
    std::fs::create_dir_all(&folder).expect("the folder of the list");
    let manifest = json!({"name": "list", "version": version}).to_string();
    std::fs::write(folder.join("manifest.json"), manifest).expect("manifest");
    std::fs::write(folder.join(file), "{}").expect("the list");
}

fn versions(folder: &Path) -> Vec<String> {
    let entries = std::fs::read_dir(folder).expect("the host's list");
    let name = |entry: std::fs::DirEntry| entry.file_name().to_string_lossy().into_owned();
    entries.flatten().map(name).collect()
}

#[tokio::test(flavor = "multi_thread")]
async fn hosts_get_the_newest_lists() {
    let (service, server) = service("chrome-lists");
    let components = service.layout.components();
    for (folder, file) in LISTS {
        put_list(&components.join(folder), "2026.9.30.1", file);
        put_list(&components.join(folder), "2026.10.12.1", file);
    }
    let mut events = client(&server, &["profile.state"]).await;
    let mut calls = client(&server, &[]).await;
    let created = calls
        .call(1, "profiles.create", json!({"meta": {"name": "T"}}))
        .await;
    assert!(created.get("result").is_some(), "{created}");
    let id = service.profiles.resolve("T").expect("id");
    let host = service.layout.host_data(&id);
    put_list(&host.join(LISTS[0].0), "2026.9.30.1", LISTS[0].1);
    put_list(&host.join("CertificateRevocation"), "9", "crl-set");
    let started = calls
        .call(2, "profiles.start", json!({"profile": "T"}))
        .await;
    assert_eq!(started["result"]["status"], "starting", "{started}");
    wait_states(&mut events, "running", 1, Duration::from_secs(30)).await;
    for (folder, file) in LISTS {
        assert_eq!(versions(&host.join(folder)), ["2026.10.12.1"], "{folder}");
        assert!(host.join(folder).join("2026.10.12.1").join(file).is_file());
    }
    assert!(
        !host.join("CertificateRevocation/9").exists(),
        "a list the service does not have"
    );
    let stopped = calls
        .call(3, "profiles.stop", json!({"profile": "T"}))
        .await;
    assert_eq!(stopped["result"]["status"], "stopped", "{stopped}");
}
