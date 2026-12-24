//! Extensions of a profile through the service on the fake engine: installed into a stopped and into a running
//! profile, switched, pinned, removed, kept over a restart; every answer is valid against `docs/api.schema.json`.

mod support;

use std::path::{Path, PathBuf};
use std::time::Duration;

use lb_server::Server;
use serde_json::{Value, json};
use support::contract::checked;
use support::{Client, client, service, wait_states};

const WAIT: Duration = Duration::from_secs(60);

/// An unpacked extension of `version` with a key when `key` is given.
fn unpacked(service: &lb_service::Service, name: &str, version: &str) -> PathBuf {
    let folder = service.layout.root().join(format!("{name}-{version}"));
    std::fs::create_dir_all(&folder).expect("folder");
    let manifest = json!({"manifest_version": 3, "name": name, "version": version});
    std::fs::write(folder.join("manifest.json"), manifest.to_string()).expect("manifest");
    folder
}

async fn create(calls: &mut Client, name: &str) {
    let created = json!({"meta": {"name": name}});
    checked(calls, 1, "profiles.create", created, None).await;
}

async fn start(server: &Server, calls: &mut Client, name: &str) {
    let mut events = client(server, &["profile.state"]).await;
    checked(calls, 2, "profiles.start", json!({"profile": name}), None).await;
    wait_states(&mut events, "running", 1, WAIT).await;
}

async fn stop(calls: &mut Client, name: &str) {
    let mut params = json!({"profile": name});
    params["timeout_ms"] = json!(20_000);
    checked(calls, 3, "profiles.stop", params, None).await;
}

/// `(name, version, enabled, pinned)` of every extension.
async fn listed(calls: &mut Client, name: &str) -> Vec<(String, String, bool, bool)> {
    let all = checked(calls, 4, "extensions.list", json!({"profile": name}), None).await;
    let text = |one: &Value, key: &str| one[key].as_str().unwrap_or_default().to_string();
    let all = all["result"]["extensions"].as_array().expect("a list");
    all.iter()
        .map(|one| {
            (
                text(one, "name"),
                text(one, "version"),
                one["enabled"] == true,
                one["pinned"] == true,
            )
        })
        .collect()
}

fn row(name: &str, version: &str, enabled: bool, pinned: bool) -> (String, String, bool, bool) {
    (name.into(), version.into(), enabled, pinned)
}

async fn install(calls: &mut Client, profile: &str, folder: &Path) -> String {
    let params = json!({"profile": profile, "path": folder.to_string_lossy()});
    let done = checked(calls, 5, "extensions.install", params, None).await;
    done["result"]["id"].as_str().expect("an id").to_string()
}

#[tokio::test(flavor = "multi_thread")]
async fn a_stopped_profile_gets_its_extensions_at_the_next_start() {
    let (service, server) = service("extensions-stopped");
    let mut calls = client(&server, &[]).await;
    create(&mut calls, "Shop").await;
    let notes = install(&mut calls, "Shop", &unpacked(&service, "Notes", "1.0")).await;
    let other = install(&mut calls, "Shop", &unpacked(&service, "Other", "3")).await;
    let pin = json!({"profile": "Shop", "extension": notes, "pinned": true});
    checked(&mut calls, 6, "extensions.update", pin, None).await;
    let off = json!({"profile": "Shop", "extension": other, "enabled": false});
    checked(&mut calls, 7, "extensions.update", off, None).await;
    let expected = vec![
        row("Notes", "1.0", true, true),
        row("Other", "3", false, false),
    ];
    assert_eq!(
        listed(&mut calls, "Shop").await,
        expected,
        "before the start"
    );

    start(&server, &mut calls, "Shop").await;
    assert_eq!(listed(&mut calls, "Shop").await, expected, "while it runs");
    stop(&mut calls, "Shop").await;
    assert_eq!(listed(&mut calls, "Shop").await, expected, "after the stop");

    let gone = json!({"profile": "Shop", "extension": notes});
    checked(&mut calls, 8, "extensions.remove", gone.clone(), None).await;
    checked(&mut calls, 9, "extensions.remove", gone, Some("not_found")).await;
    start(&server, &mut calls, "Shop").await;
    let left = vec![row("Other", "3", false, false)];
    assert_eq!(listed(&mut calls, "Shop").await, left);
    stop(&mut calls, "Shop").await;
    let get = checked(
        &mut calls,
        10,
        "profiles.get",
        json!({"profile": "Shop"}),
        None,
    )
    .await;
    assert!(
        get["result"]["profile"]["start"]
            .get("extensions")
            .is_none()
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn a_running_profile_gets_them_at_once() {
    let (service, server) = service("extensions-running");
    let mut calls = client(&server, &[]).await;
    let mut events = client(&server, &["extensions.changed"]).await;
    create(&mut calls, "Shop").await;
    start(&server, &mut calls, "Shop").await;
    let id = install(&mut calls, "Shop", &unpacked(&service, "Notes", "1.10")).await;
    let changed = events.receive_within(WAIT).await;
    assert_eq!(changed["params"]["enabled"], json!([id]));
    let older = json!({"profile": "Shop",
        "path": unpacked(&service, "Notes", "1.9").to_string_lossy()});
    checked(&mut calls, 6, "extensions.install", older, Some("conflict")).await;
    let again = install(&mut calls, "Shop", &unpacked(&service, "Notes", "1.11")).await;
    assert_eq!(again, id, "a later version is an update");
    assert_eq!(
        listed(&mut calls, "Shop").await,
        [row("Notes", "1.11", true, false)]
    );
    let off = json!({"profile": "Shop", "extension": id, "enabled": false, "pinned": true});
    checked(&mut calls, 7, "extensions.update", off, None).await;
    stop(&mut calls, "Shop").await;
    assert_eq!(
        listed(&mut calls, "Shop").await,
        [row("Notes", "1.11", false, true)]
    );
    start(&server, &mut calls, "Shop").await;
    let remove = json!({"profile": "Shop", "extension": id});
    checked(&mut calls, 8, "extensions.remove", remove, None).await;
    assert_eq!(listed(&mut calls, "Shop").await, []);
    stop(&mut calls, "Shop").await;
}

#[tokio::test(flavor = "multi_thread")]
async fn one_package_serves_several_profiles() {
    let (service, server) = service("extensions-library");
    let mut calls = client(&server, &[]).await;
    create(&mut calls, "One").await;
    create(&mut calls, "Two").await;
    let first = install(&mut calls, "One", &unpacked(&service, "Notes", "1.0")).await;
    let list = checked(&mut calls, 6, "extensions.library.list", json!({}), None).await;
    let package = list["result"]["packages"][0]["package"].clone();
    let from_library = json!({"profile": "Two", "package": package, "enable": false, "pin": true});
    let second = checked(&mut calls, 7, "extensions.install", from_library, None).await;
    assert_ne!(
        second["result"]["id"], first,
        "without a key every profile has its own id"
    );
    assert_eq!(
        listed(&mut calls, "Two").await,
        [row("Notes", "1.0", false, true)]
    );
    let target = json!({"package": package});
    checked(
        &mut calls,
        8,
        "extensions.library.remove",
        target.clone(),
        None,
    )
    .await;
    checked(
        &mut calls,
        9,
        "extensions.library.remove",
        target,
        Some("not_found"),
    )
    .await;
    start(&server, &mut calls, "One").await;
    assert_eq!(
        listed(&mut calls, "One").await,
        [row("Notes", "1.0", true, false)]
    );
    stop(&mut calls, "One").await;
}

#[tokio::test(flavor = "multi_thread")]
async fn a_clone_without_data_has_the_extensions_too() {
    let (service, server) = service("extensions-clone");
    let mut calls = client(&server, &[]).await;
    create(&mut calls, "Shop").await;
    let id = install(&mut calls, "Shop", &unpacked(&service, "Notes", "1.0")).await;
    let clone = json!({"profile": "Shop", "name": "Shop 2"});
    let cloned = checked(&mut calls, 6, "profiles.clone", clone, None).await;
    let on = &cloned["result"]["profile"]["start"]["extensions"];
    assert_eq!(on.as_array().map(Vec::len), Some(1), "{cloned}");
    assert_ne!(on[0], id);
    assert_eq!(
        listed(&mut calls, "Shop 2").await,
        [row("Notes", "1.0", true, false)]
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn wrong_calls_are_answered_with_their_reason() {
    let (service, server) = service("extensions-errors");
    let mut calls = client(&server, &[]).await;
    create(&mut calls, "Shop").await;
    let page = service.layout.root().join("page.html");
    std::fs::write(&page, "<html>").expect("written");
    let folder = unpacked(&service, "Notes", "1.0")
        .to_string_lossy()
        .into_owned();
    let package = "0".repeat(32);
    for (params, kind) in [
        (json!({"profile": "Shop"}), "invalid_params"),
        (
            json!({"profile": "Shop", "path": "Notes"}),
            "invalid_params",
        ),
        (
            json!({"profile": "Shop", "path": page.to_string_lossy()}),
            "invalid_params",
        ),
        (
            json!({"profile": "Shop", "path": folder, "package": package}),
            "invalid_params",
        ),
        (json!({"profile": "Shop", "package": package}), "not_found"),
        (json!({"profile": "Nobody", "path": folder}), "not_found"),
    ] {
        checked(&mut calls, 6, "extensions.install", params, Some(kind)).await;
    }
    let update = json!({"profile": "Shop", "extension": "a".repeat(32), "enabled": true});
    checked(
        &mut calls,
        7,
        "extensions.update",
        update,
        Some("not_found"),
    )
    .await;
}
