//! How a release reaches the profiles of a computer: a few first, all of them later, and none when it was taken back.
//! This binary never sets `LB_ENGINE_EXECUTABLE`: profiles run on installed engines.

mod support;

use std::time::Duration;

use lb_api::methods::service::settings::EnginePace;
use lb_engine_store::rollout::place;
use lb_profile_schema::EngineVersion;
use lb_service::updates::apply_policy;
use serde_json::{Value, json};
use support::engine_bench::{Bench, bench, call, ok, refused, running};
use support::releases::{publish_now, withdraw};
use support::{Client, client};

const SETTLED: &str = "158.0.8127.100";
const FRESH: &str = "158.0.8127.107";
const NEWER: &str = "158.0.8127.110";
const REASON: &str = "Sites can tell this engine by its video formats.";

/// The settled engine is installed, the fresh one came out now and was installed by the update policy.
async fn updated(name: &str, pace: &str) -> (Bench, Client, Client) {
    let bench = bench(name).await;
    let events = client(&bench.server, &["profile.state"]).await;
    let mut calls = client(&bench.server, &[]).await;
    bench.publish(SETTLED);
    ok(&mut calls, 1, "engines.install", json!({})).await;
    let channel = &bench.channel;
    publish_now(&channel.folder, &channel.base, FRESH, 1, pace);
    let installed = apply_policy(&bench.service).await.expect("installs");
    assert_eq!(installed.map(|v| v.0).as_deref(), Some(FRESH));
    (bench, events, calls)
}

fn set_pace(bench: &Bench, pace: EnginePace) {
    let mut settings = bench.service.settings();
    settings.engine_pace = pace;
    bench.service.set_settings(settings).expect("settings");
}

async fn create(calls: &mut Client, name: &str) {
    let params = json!({"meta": {"name": name}});
    ok(calls, 90, "profiles.create", params).await;
}

/// The engine a profile runs on when it is started and stopped once.
async fn runs_on(events: &mut Client, calls: &mut Client, profile: &str) -> Value {
    let engine = running(events, calls, 91, profile).await["engine"].clone();
    ok(calls, 93, "profiles.stop", json!({"profile": profile})).await;
    engine
}

/// Two new profiles: one the first quarter of the profiles holds, and one it does not.
async fn first_and_last(bench: &Bench, calls: &mut Client) -> (String, String) {
    let (mut first, mut last) = (None, None);
    for number in 0.. {
        assert!(number < 80, "80 profiles and all on one side");
        let name = format!("P{number}");
        create(calls, &name).await;
        let id = bench.service.profiles.resolve(&name).expect("the profile");
        match place(&id, &EngineVersion(FRESH.into())) < 25 {
            true => first = Some(name),
            false => last = Some(name),
        }
        if let (Some(first), Some(last)) = (&first, &last) {
            return (first.clone(), last.clone());
        }
    }
    unreachable!()
}

#[tokio::test(flavor = "multi_thread")]
async fn a_fresh_engine_reaches_a_few_profiles_first() {
    let (bench, mut events, mut calls) = updated("steps", "quick").await;
    let list = ok(&mut calls, 2, "engines.list", json!({})).await;
    let (fresh, settled) = (&list["engines"][0], &list["engines"][1]);
    assert_eq!(
        (&fresh["version"], &fresh["build"]),
        (&json!(FRESH), &json!(1))
    );
    assert_eq!(fresh["rollout"]["percent"], 25, "{fresh}");
    assert!(fresh["rollout"]["everybody_at"].is_string(), "{fresh}");
    assert_eq!(settled["rollout"], json!({"percent": 100}), "{settled}");
    let (first, last) = first_and_last(&bench, &mut calls).await;
    assert_eq!(runs_on(&mut events, &mut calls, &first).await, FRESH);
    assert_eq!(runs_on(&mut events, &mut calls, &last).await, SETTLED);
    let by_hand = json!({"profile": last, "engine": FRESH});
    ok(&mut calls, 3, "profiles.start", by_hand).await;
    support::wait_states(&mut events, "running", 1, Duration::from_secs(30)).await;
    ok(&mut calls, 4, "profiles.stop", json!({"profile": last})).await;
    assert_eq!(
        runs_on(&mut events, &mut calls, &last).await,
        FRESH,
        "moved by hand, it stays there"
    );
    create(&mut calls, "Later").await;
    set_pace(&bench, EnginePace::AtOnce);
    assert_eq!(runs_on(&mut events, &mut calls, "Later").await, FRESH);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_computer_without_an_engine_starts_with_the_settled_one() {
    let bench = bench("first").await;
    let mut calls = client(&bench.server, &[]).await;
    let channel = &bench.channel;
    bench.publish(SETTLED);
    publish_now(&channel.folder, &channel.base, FRESH, 1, "careful");
    let first = ok(&mut calls, 1, "engines.install", json!({})).await;
    assert_eq!(first["version"], SETTLED, "every profile will run on it");
    let next = apply_policy(&bench.service).await.expect("installs");
    assert_eq!(next.map(|v| v.0).as_deref(), Some(FRESH));
    let of_one = json!({"version": FRESH});
    ok(&mut calls, 2, "engines.remove", of_one).await;
    ok(&mut calls, 3, "engines.remove", json!({"version": SETTLED})).await;
    set_pace(&bench, EnginePace::AtOnce);
    let newest = ok(&mut calls, 4, "engines.install", json!({})).await;
    assert_eq!(newest["version"], FRESH, "who wants everything at once");
}

/// Everything at once, one profile on the fresh engine, which is then taken back.
async fn taken_back(name: &str) -> (Bench, Client, Client) {
    let (bench, mut events, mut calls) = updated(name, "careful").await;
    set_pace(&bench, EnginePace::AtOnce);
    create(&mut calls, "Used").await;
    assert_eq!(runs_on(&mut events, &mut calls, "Used").await, FRESH);
    withdraw(&bench.channel.folder, FRESH, 1, REASON);
    (bench, events, calls)
}

#[tokio::test(flavor = "multi_thread")]
async fn a_withdrawn_engine_is_told_once_and_takes_nobody() {
    let (bench, mut events, mut calls) = taken_back("withdrawn").await;
    let mut notices = client(&bench.server, &["engine.withdrawn"]).await;
    let updates = ok(&mut calls, 5, "engines.check_updates", json!({})).await;
    assert_eq!(updates["installed"], SETTLED);
    assert_eq!(updates["available"], SETTLED, "{updates}");
    assert_eq!(
        notices.receive().await["params"],
        json!({"version": FRESH, "build": 1, "reason": REASON})
    );
    ok(&mut calls, 6, "engines.check_updates", json!({})).await;
    let again = notices.try_receive_within(Duration::from_millis(500)).await;
    assert_eq!(again, None, "told once");
    let list = ok(&mut calls, 7, "engines.list", json!({})).await;
    let fresh = &list["engines"][0];
    assert_eq!(fresh["withdrawn"], json!({"reason": REASON}));
    assert!(fresh.get("rollout").is_none(), "{fresh}");
    refused(&mut calls, 8, json!({"version": FRESH}), "withdrawn").await;
    assert_eq!(
        apply_policy(&bench.service).await,
        Ok(None),
        "nothing to install"
    );
    bench.service.updates.set_channel(None);
    create(&mut calls, "Another").await;
    assert_eq!(
        runs_on(&mut events, &mut calls, "Another").await,
        SETTLED,
        "without a network too"
    );
    assert_eq!(
        runs_on(&mut events, &mut calls, "Used").await,
        FRESH,
        "a profile never gets a younger browser"
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn a_newer_engine_takes_the_profiles_of_a_withdrawn_one_at_once() {
    let (bench, mut events, mut calls) = taken_back("newer").await;
    set_pace(&bench, EnginePace::StepByStep);
    assert_eq!(apply_policy(&bench.service).await, Ok(None));
    let channel = &bench.channel;
    publish_now(&channel.folder, &channel.base, NEWER, 1, "careful");
    let installed = apply_policy(&bench.service).await.expect("installs");
    assert_eq!(installed.map(|v| v.0).as_deref(), Some(NEWER));
    let list = ok(&mut calls, 20, "engines.list", json!({})).await;
    let newer = &list["engines"][0];
    assert_eq!(newer["rollout"]["percent"], 5, "its first day: {newer}");
    assert_eq!(runs_on(&mut events, &mut calls, "Used").await, NEWER);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_repair_takes_the_place_of_a_withdrawn_engine() {
    let (bench, mut events, mut calls) = taken_back("repair").await;
    set_pace(&bench, EnginePace::StepByStep);
    let channel = &bench.channel;
    publish_now(&channel.folder, &channel.base, FRESH, 2, "careful");
    let installed = apply_policy(&bench.service).await.expect("installs");
    assert_eq!(installed.map(|v| v.0).as_deref(), Some(FRESH));
    let profile = running(&mut events, &mut calls, 10, "Used").await;
    assert_eq!(profile["engine"], FRESH);
    let list = ok(&mut calls, 12, "engines.list", json!({})).await;
    let on: Vec<(&Value, &Value)> = list["engines"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|e| (&e["build"], &e["running_profiles"]))
        .collect();
    let (one, two, none) = (json!(1), json!(2), json!(0));
    assert_eq!(on, [(&two, &one), (&one, &none), (&one, &none)], "{list}");
    ok(&mut calls, 13, "profiles.stop", json!({"profile": "Used"})).await;
}

#[tokio::test(flavor = "multi_thread")]
async fn a_withdrawn_only_engine_starts_nothing_until_another_one_comes() {
    let bench = bench("only").await;
    let mut events = client(&bench.server, &["profile.state"]).await;
    let mut calls = client(&bench.server, &[]).await;
    let channel = &bench.channel;
    publish_now(&channel.folder, &channel.base, FRESH, 1, "careful");
    ok(&mut calls, 1, "engines.install", json!({})).await;
    withdraw(&channel.folder, FRESH, 1, REASON);
    assert_eq!(
        apply_policy(&bench.service).await,
        Ok(None),
        "nothing else yet"
    );
    create(&mut calls, "New").await;
    let start = json!({"profile": "New"});
    let answer = call(&mut calls, 2, "profiles.start", start).await;
    let problem = &answer["error"]["data"];
    assert_eq!(problem["kind"], "engine_unavailable", "{answer}");
    assert_eq!(problem["detail"], "engine_withdrawn", "{answer}");
    bench.publish(SETTLED);
    let installed = apply_policy(&bench.service).await.expect("installs");
    assert_eq!(installed.map(|v| v.0).as_deref(), Some(SETTLED));
    assert_eq!(runs_on(&mut events, &mut calls, "New").await, SETTLED);
}
