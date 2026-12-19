//! Google's Widevine module through the service, without a download (the module is put into the data folder by hand):
//! a host finds it in its own folder, `service.info` names it, and with the setting off the next host gets none.

mod support;

use std::path::Path;
use std::time::Duration;

use serde_json::json;
use support::{Client, client, service, wait_states};

const VERSION: &str = "4.10.3112.0";

fn put_module(folder: &Path) {
    let library = folder.join("_platform_specific").join("win_x64");
    std::fs::create_dir_all(&library).expect("the module's folders");
    std::fs::write(
        folder.join("manifest.json"),
        json!({"version": VERSION}).to_string(),
    )
    .expect("manifest");
    std::fs::write(library.join("widevinecdm.dll"), b"module").expect("library");
}

async fn run_once(events: &mut Client, calls: &mut Client, id: u64) {
    let started = calls
        .call(id, "profiles.start", json!({"profile": "W"}))
        .await;
    assert_eq!(started["result"]["status"], "starting", "{started}");
    wait_states(events, "running", 1, Duration::from_secs(30)).await;
    let stopped = calls
        .call(id + 1, "profiles.stop", json!({"profile": "W"}))
        .await;
    assert_eq!(stopped["result"]["status"], "stopped", "{stopped}");
}

#[tokio::test(flavor = "multi_thread")]
async fn hosts_get_the_module_while_the_setting_is_on() {
    let (service, server) = service("widevine");
    put_module(&service.layout.widevine().join(VERSION));
    let mut events = client(&server, &["profile.state"]).await;
    let mut calls = client(&server, &[]).await;
    let created = calls
        .call(1, "profiles.create", json!({"meta": {"name": "W"}}))
        .await;
    assert!(created.get("result").is_some(), "{created}");
    let info = calls.call(2, "service.info", json!({})).await;
    assert_eq!(info["result"]["widevine"], VERSION, "{info}");
    run_once(&mut events, &mut calls, 3).await;
    let id = service.profiles.resolve("W").expect("id");
    let placed = service.layout.host_data(&id).join("WidevineCdm");
    assert!(placed.join(VERSION).join("manifest.json").is_file());
    assert!(
        placed
            .join(VERSION)
            .join("_platform_specific/win_x64/widevinecdm.dll")
            .is_file()
    );
    let mut settings = calls.call(5, "service.settings.get", json!({})).await["result"].clone();
    assert_eq!(settings["widevine"], true, "on by default");
    settings["widevine"] = json!(false);
    let stored = calls
        .call(6, "service.settings.set", json!({"settings": settings}))
        .await;
    assert_eq!(stored["result"]["widevine"], false, "{stored}");
    let info = calls.call(7, "service.info", json!({})).await;
    assert!(info["result"].get("widevine").is_none(), "{info}");
    run_once(&mut events, &mut calls, 8).await;
    assert!(
        !placed.join(VERSION).exists(),
        "a host gets no module while the setting is off"
    );
}
