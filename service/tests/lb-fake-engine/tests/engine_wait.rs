//! A computer whose engine is still on its way: starts wait for it and go on by themselves, all of them share one
//! installation, and everybody sees where it stands. This binary never sets `LB_ENGINE_EXECUTABLE`.

mod support;

use std::sync::atomic::Ordering;
use std::time::Duration;

use serde_json::{Value, json};
use support::engine_bench::{Bench, bench, call, ok, stall};
use support::{Client, client, wait_states};

const VERSION: &str = "158.0.8127.100";
const PATIENCE: Duration = Duration::from_secs(30);

async fn create(calls: &mut Client, names: &[&str]) {
    for name in names {
        ok(calls, 1, "profiles.create", json!({"meta": {"name": name}})).await;
    }
}

async fn start(calls: &mut Client, profile: &str) -> Value {
    ok(calls, 2, "profiles.start", json!({"profile": profile})).await
}

async fn get(calls: &mut Client, profile: &str) -> Value {
    ok(calls, 3, "profiles.get", json!({"profile": profile})).await
}

/// Waits until the installation stands where `wanted` says.
async fn until(watching: &mut Client, wanted: impl Fn(&Value) -> bool) -> Value {
    let search = async {
        loop {
            let message = watching.receive().await;
            assert_eq!(message["method"], "engine.install_state");
            if wanted(&message["params"]) {
                return message["params"].clone();
            }
        }
    };
    tokio::time::timeout(PATIENCE, search)
        .await
        .expect("in time")
}

async fn clients(bench: &Bench) -> (Client, Client, Client) {
    (
        client(&bench.server, &["profile.state"]).await,
        client(&bench.server, &["engine.install_state"]).await,
        client(&bench.server, &[]).await,
    )
}

/// Starts profiles whose engine comes halfway until the returned file is removed.
async fn start_waiting(bench: &Bench, calls: &mut Client, names: &[&str]) -> std::path::PathBuf {
    bench.publish(VERSION);
    let stalled = stall(bench, VERSION);
    create(calls, names).await;
    for name in names {
        let started = start(calls, name).await;
        assert_eq!(started["status"], "starting", "{started}");
        assert_eq!(started["waiting_for"], "engine", "{started}");
    }
    stalled
}

#[tokio::test(flavor = "multi_thread")]
async fn starts_wait_for_the_engine_and_go_on_by_themselves() {
    let bench = bench("wait").await;
    let (mut events, mut watching, mut calls) = clients(&bench).await;
    let stalled = start_waiting(&bench, &mut calls, &["A", "B"]).await;
    let state = until(&mut watching, |state| state["stage"] == "downloading").await;
    assert_eq!(state["version"], VERSION);
    assert_eq!(state["missing"], true);
    assert!(state["done_bytes"].as_u64() < state["total_bytes"].as_u64());
    let now = ok(&mut calls, 4, "engines.install_state", json!({})).await;
    assert_eq!(now["stage"], "downloading", "who asks later sees it too");
    let waiting = ok(
        &mut calls,
        5,
        "profiles.list",
        json!({"status": "starting"}),
    )
    .await;
    assert_eq!(waiting["total"], 2);
    assert_eq!(waiting["profiles"][0]["waiting_for"], "engine");

    std::fs::remove_file(stalled).expect("the rest arrives");
    until(&mut watching, |state| state["stage"] == "unpacking").await;
    let there = until(&mut watching, |state| state["stage"] == "installed").await;
    assert_eq!(there["missing"], false);
    let told = wait_states(&mut events, "running", 2, PATIENCE).await;
    let goes_on = told.iter().map(|message| &message["params"]);
    let goes_on =
        goes_on.filter(|state| state["engine"] == VERSION && state["status"] == "starting");
    assert_eq!(goes_on.count(), 2, "the wait is over: {told:?}");
    for name in ["A", "B"] {
        let profile = get(&mut calls, name).await;
        assert_eq!(profile["engine"], VERSION);
        assert!(profile.get("waiting_for").is_none(), "{profile}");
        ok(&mut calls, 7, "profiles.stop", json!({"profile": name})).await;
    }
    let requests = bench.channel.requests.load(Ordering::Relaxed);
    assert_eq!(
        requests, 3,
        "the list, the manifest and one archive for all"
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn a_stop_ends_the_wait_of_one_profile_not_the_download() {
    let bench = bench("wait-stopped").await;
    let (mut events, mut watching, mut calls) = clients(&bench).await;
    let stalled = start_waiting(&bench, &mut calls, &["A", "B"]).await;
    until(&mut watching, |state| state["stage"] == "downloading").await;
    let stopped = ok(&mut calls, 6, "profiles.stop", json!({"profile": "B"})).await;
    assert_eq!(stopped["status"], "stopped", "{stopped}");
    assert!(stopped.get("waiting_for").is_none(), "{stopped}");
    assert!(
        stopped.get("error").is_none(),
        "nothing went wrong: {stopped}"
    );
    std::fs::remove_file(stalled).expect("the rest arrives");
    wait_states(&mut events, "running", 1, PATIENCE).await;
    assert_eq!(get(&mut calls, "A").await["status"], "running");
    assert_eq!(get(&mut calls, "B").await["status"], "stopped");
    ok(&mut calls, 7, "profiles.stop", json!({"profile": "A"})).await;
}

#[tokio::test(flavor = "multi_thread")]
async fn an_engine_that_does_not_come_stops_the_waiting_profiles_once() {
    let bench = bench("wait-failed").await;
    let (mut events, mut watching, mut calls) = clients(&bench).await;
    create(&mut calls, &["A", "B"]).await;
    start(&mut calls, "A").await;
    let failed = until(&mut watching, |state| state["stage"] == "failed").await;
    let detail = &failed["error"]["data"]["detail"];
    assert_eq!(detail, "engine_download", "{failed}");
    let told = wait_states(&mut events, "stopped", 1, PATIENCE).await;
    let reason = told.last().expect("told")["params"]["error"].clone();
    assert_eq!(reason, failed["error"]["message"]);
    assert_eq!(
        get(&mut calls, "A").await["error"],
        reason,
        "who asks later hears it too"
    );

    bench.publish(VERSION);
    let stalled = stall(&bench, VERSION);
    start(&mut calls, "A").await;
    until(&mut watching, |state| state["stage"] == "downloading").await;
    start(&mut calls, "B").await;
    assert!(get(&mut calls, "A").await.get("error").is_none());
    let cancelled = ok(&mut calls, 8, "engines.cancel_install", json!({})).await;
    assert_eq!(cancelled["cancelled"], true);
    let ended = until(&mut watching, |state| state["stage"] == "failed").await;
    assert_eq!(ended["error"]["data"]["detail"], "cancelled", "{ended}");
    wait_states(&mut events, "stopped", 2, PATIENCE).await;
    std::fs::remove_file(stalled).expect("nothing holds it");
    start(&mut calls, "B").await;
    wait_states(&mut events, "running", 1, PATIENCE).await;
    ok(&mut calls, 9, "profiles.stop", json!({"profile": "B"})).await;
}

#[tokio::test(flavor = "multi_thread")]
async fn a_start_without_a_way_to_an_engine_fails_at_once() {
    let bench = bench("wait-nothing").await;
    let mut calls = client(&bench.server, &[]).await;
    create(&mut calls, &["A"]).await;
    let dev = json!({"profile": "A", "engine": "dev"});
    let answer = call(&mut calls, 4, "profiles.start", dev).await;
    assert_eq!(
        answer["error"]["data"]["kind"], "engine_unavailable",
        "{answer}"
    );
    bench.service.updates.set_channel(None);
    let answer = call(&mut calls, 5, "profiles.start", json!({"profile": "A"})).await;
    assert_eq!(
        answer["error"]["data"]["kind"], "engine_unavailable",
        "{answer}"
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn a_computer_without_an_engine_fetches_it_when_the_service_starts() {
    let bench = bench("wait-first").await;
    let mut watching = client(&bench.server, &["engine.install_state"]).await;
    bench.publish(VERSION);
    let updates = tokio::spawn(lb_service::updates::run(bench.service.clone()));
    let there = until(&mut watching, |state| state["stage"] == "installed").await;
    assert_eq!(there["version"], VERSION);
    updates.abort();
}
