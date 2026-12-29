//! Profiles that go through Tor: a start waits for the connection and goes on by itself, the values follow the exit,
//! and a profile that cannot leave through Tor does not run. This binary never sets `LB_GEO_OFFLINE`.

mod support;

use std::time::Duration;

use lb_api::methods::tor::status::TorProblem;
use lb_test_proxies::tor::Gate;
use lb_tor::network::Trouble;
use serde_json::{Value, json};
use support::tor_bench::{LIMIT, bench};
use support::wait_states;

/// The keys of the warnings, the states and what they wait for, in order.
fn told(events: &[Value]) -> Vec<String> {
    let one = |event: &Value| {
        let params = &event["params"];
        let text = params["message_key"]
            .as_str()
            .or(params["status"].as_str())?;
        let wait = params["waiting_for"]
            .as_str()
            .map(|wait| format!(" ({wait})"));
        Some(format!("{text}{}", wait.unwrap_or_default()))
    };
    events.iter().filter_map(one).collect()
}

#[tokio::test(flavor = "multi_thread")]
async fn a_start_waits_for_tor_and_takes_the_values_of_the_exit() {
    let mut bench = bench("waits", Gate::Closed).await;
    let off = bench.call("tor.status", json!({})).await;
    assert_eq!(off["stage"], "off", "nobody needs it yet");
    bench
        .create("Los Angeles", json!({"tor": {"country": "US"}}))
        .await;
    bench.start("Los Angeles").await;
    let mut seen = wait_states(&mut bench.events, "starting", 2, LIMIT).await;
    bench.network.reaches(40);
    let got_there = async {
        loop {
            let state = bench.call("tor.status", json!({})).await;
            if state["percent"] == 40 {
                return state;
            }
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
    };
    let state = tokio::time::timeout(LIMIT, got_there).await;
    assert_eq!(state.expect("40 percent")["stage"], "connecting");
    let waiting = bench
        .call("profiles.get", json!({"profile": "Los Angeles"}))
        .await;
    assert_eq!(waiting["waiting_for"], "tor", "{waiting}");
    assert!(bench.network.seen.all().is_empty());

    bench.network.set(Gate::Open);
    seen.extend(wait_states(&mut bench.events, "running", 1, LIMIT).await);
    assert_eq!(
        told(&seen),
        ["starting", "starting (tor)", "starting", "running"]
    );
    assert_eq!(bench.zone("Los Angeles"), "America/Los_Angeles");
    let list = bench.call("profiles.list", json!({})).await;
    let tor = &list["profiles"][0]["tor"];
    assert_eq!(
        (&tor["country"], &tor["exit"]),
        (&json!("US"), &json!("US")),
        "{list}"
    );
    assert_eq!(bench.call("tor.status", json!({})).await["stage"], "ready");
    let all = bench.network.seen.all();
    assert!(
        all.iter().all(|seen| seen.contains("198.51.100.5")),
        "{all:?}"
    );
    bench.stop("Los Angeles").await;
}

#[tokio::test(flavor = "multi_thread")]
async fn a_profile_does_not_run_without_tor() {
    let blocked = Trouble {
        problem: TorProblem::Blocked,
        detail: "no relay answered".into(),
    };
    let mut bench = bench("blocked", Gate::Refuses(blocked)).await;
    bench.create("A", json!({"tor": {}})).await;
    bench.start("A").await;
    let seen = wait_states(&mut bench.events, "stopped", 1, LIMIT).await;
    let all = [
        "starting",
        "starting (tor)",
        "network.tor_unavailable",
        "stopped",
    ];
    assert_eq!(told(&seen), all);
    let warning = seen
        .iter()
        .find(|event| event["method"] == "profile.warning");
    assert_eq!(
        warning.expect("warning")["params"]["args"]["problem"],
        "blocked"
    );
    let error = seen.last().expect("state")["params"]["error"].as_str();
    assert!(
        error
            .expect("a reason")
            .contains("does not let connections to Tor")
    );
    let more = bench
        .events
        .try_receive_within(Duration::from_secs(3))
        .await;
    assert!(more.is_none(), "not started again: {more:?}");

    // Nobody leaves in the country that was chosen.
    bench.network.set(Gate::Open);
    bench.create("B", json!({"tor": {"country": "AQ"}})).await;
    bench.start("B").await;
    let seen = wait_states(&mut bench.events, "stopped", 1, LIMIT).await;
    let error = seen.last().expect("state")["params"]["error"].as_str();
    assert!(
        error.expect("a reason").contains("Tor has no exit in AQ"),
        "{error:?}"
    );
    assert!(bench.network.seen.all().is_empty(), "and never another way");
}

#[tokio::test(flavor = "multi_thread")]
async fn a_stop_ends_the_wait_for_tor() {
    let mut bench = bench("stopped", Gate::Closed).await;
    bench.create("A", json!({"tor": {}})).await;
    bench.start("A").await;
    wait_states(&mut bench.events, "starting", 2, LIMIT).await;
    let asked = std::time::Instant::now();
    bench.stop("A").await;
    assert!(
        asked.elapsed() < Duration::from_secs(4),
        "{:?}",
        asked.elapsed()
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn a_running_profile_gets_another_exit_in_its_country() {
    let mut bench = bench("exit", Gate::Open).await;
    bench
        .create("Berlin", json!({"tor": {"country": "DE"}}))
        .await;
    bench.create("Direct", json!({})).await;
    assert_eq!(
        bench.exit_refused("Berlin").await,
        "invalid_state",
        "not running"
    );
    bench.start("Berlin").await;
    wait_states(&mut bench.events, "running", 1, LIMIT).await;
    assert_eq!(bench.zone("Berlin"), "Europe/Berlin");
    let given = bench
        .call("profiles.change_exit", json!({"profile": "Berlin"}))
        .await;
    assert_eq!(given["exit"]["ips"][0], "192.0.2.77", "{given}");
    assert_eq!(bench.zone("Berlin"), "Europe/Berlin");

    // The circuit breaks: the next one is looked at too, and the profile runs on.
    bench.network.breaks();
    let again = bench
        .call("profiles.change_exit", json!({"profile": "Berlin"}))
        .await;
    assert_eq!(again["exit"]["country"], "DE", "{again}");
    bench.stop("Berlin").await;

    bench.start("Direct").await;
    wait_states(&mut bench.events, "running", 1, LIMIT).await;
    assert_eq!(bench.exit_refused("Direct").await, "not_supported");
    bench.stop("Direct").await;
}
