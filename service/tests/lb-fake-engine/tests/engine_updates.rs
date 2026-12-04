//! Engine versions through the service on a test release channel: updates while profiles run, refused signatures
//! and hashes, the update policy. This binary never sets `LB_ENGINE_EXECUTABLE`: profiles run on installed engines.

mod support;

use lb_api::methods::service::settings::UpdatePolicy;
use serde_json::json;
use support::Client;
use support::client;
use support::engine_bench::{Bench, bench, call, ok, refused, running, walk};
use support::releases::{RELEASE_SEED, STRANGER_SEED, manifest, publish, write_manifest, zip_name};

#[tokio::test(flavor = "multi_thread")]
async fn an_update_keeps_running_profiles_on_their_version() {
    let bench = bench("running").await;
    let mut events = client(&bench.server, &["profile.state"]).await;
    let mut progress = client(&bench.server, &["engine.install_progress"]).await;
    let mut calls = client(&bench.server, &[]).await;
    bench.publish("158.0.8127.100");
    assert_eq!(
        ok(&mut calls, 1, "engines.install", json!({})).await["version"],
        "158.0.8127.100"
    );
    assert_eq!(
        progress.receive().await["method"],
        "engine.install_progress"
    );
    for (n, name) in ["P1", "P2"].iter().enumerate() {
        ok(
            &mut calls,
            2 + n as u64,
            "profiles.create",
            json!({"meta": {"name": name}}),
        )
        .await;
    }
    assert_eq!(
        running(&mut events, &mut calls, 10, "P1").await["engine"],
        "158.0.8127.100"
    );
    update_while_running(&bench, &mut events, &mut calls).await;
    rollback_and_downgrade(&bench, &mut events, &mut calls).await;
}

/// A newer release is installed while P1 runs on the older one; P2 starts on the newer one.
async fn update_while_running(bench: &Bench, events: &mut Client, calls: &mut Client) {
    bench.publish("158.0.8127.107");
    let updates = ok(calls, 20, "engines.check_updates", json!({})).await;
    assert_eq!(
        (updates["installed"].clone(), updates["available"].clone()),
        (json!("158.0.8127.100"), json!("158.0.8127.107"))
    );
    assert_eq!(
        ok(calls, 21, "engines.install", json!({})).await["version"],
        "158.0.8127.107"
    );
    let p1 = ok(calls, 22, "profiles.get", json!({"profile": "P1"})).await;
    assert_eq!(
        (p1["status"].clone(), p1["engine"].clone()),
        (json!("running"), json!("158.0.8127.100"))
    );
    assert_eq!(
        running(events, calls, 30, "P2").await["engine"],
        "158.0.8127.107"
    );
    let list = ok(calls, 40, "engines.list", json!({})).await;
    assert_eq!(list["engines"].as_array().map(Vec::len), Some(2));
    assert_eq!(list["engines"][1]["running_profiles"], 1);
    let busy = call(
        calls,
        41,
        "engines.remove",
        json!({"version": "158.0.8127.100"}),
    )
    .await;
    assert_eq!(busy["error"]["data"]["kind"], "conflict", "{busy}");
}

/// Removing the new engine falls back to the previous one, but a profile that ran on the new one never gets younger.
async fn rollback_and_downgrade(bench: &Bench, events: &mut Client, calls: &mut Client) {
    for (n, name) in ["P1", "P2"].iter().enumerate() {
        ok(
            calls,
            50 + n as u64,
            "profiles.stop",
            json!({"profile": name}),
        )
        .await;
    }
    ok(
        calls,
        60,
        "profiles.create",
        json!({"meta": {"name": "P3"}}),
    )
    .await;
    ok(
        calls,
        61,
        "engines.remove",
        json!({"version": "158.0.8127.107"}),
    )
    .await;
    assert_eq!(
        running(events, calls, 62, "P3").await["engine"],
        "158.0.8127.100",
        "rollback to the kept release"
    );
    let younger = call(calls, 70, "profiles.start", json!({"profile": "P2"})).await;
    assert_eq!(
        younger["error"]["data"]["kind"], "incompatible",
        "{younger}"
    );
    ok(calls, 71, "profiles.stop", json!({"profile": "P3"})).await;
    assert_eq!(bench.service.running_count(), 0);
}

#[tokio::test(flavor = "multi_thread")]
async fn bad_signatures_and_hashes_are_refused() {
    let bench = bench("refused").await;
    let mut calls = client(&bench.server, &[]).await;
    let folder = bench.channel.folder.clone();
    publish(
        &folder,
        &bench.channel.base,
        "158.0.8127.101",
        1,
        &STRANGER_SEED,
    );
    let stranger = refused(&mut calls, 1, json!({}), "unknown key").await;
    assert_eq!(stranger["error"]["data"]["kind"], "incompatible");
    let mut tampered = lb_signing::sign(
        &manifest(&folder, &bench.channel.base, "158.0.8127.101", 1),
        &RELEASE_SEED,
    );
    tampered["min_service"] = json!("0.0.1");
    write_manifest(&folder, "158.0.8127.101", 1, &tampered);
    refused(&mut calls, 2, json!({}), "does not match").await;
    bench.publish("158.0.8127.102");
    let zip = folder.join(zip_name("158.0.8127.102", 1));
    let mut bytes = std::fs::read(&zip).expect("zip");
    let middle = bytes.len() / 2;
    bytes[middle] ^= 0xff;
    std::fs::write(&zip, &bytes).expect("corrupt");
    refused(
        &mut calls,
        3,
        json!({"version": "158.0.8127.102"}),
        "SHA-256",
    )
    .await;
    bytes.push(0);
    std::fs::write(&zip, &bytes).expect("longer");
    refused(
        &mut calls,
        4,
        json!({"version": "158.0.8127.102"}),
        "larger",
    )
    .await;
    let list = ok(&mut calls, 5, "engines.list", json!({})).await;
    assert_eq!(list["engines"], json!([]), "nothing installed");
    let engines = bench.service.layout.engines();
    let leftovers: Vec<_> = walk(&engines).into_iter().filter(|p| !p.is_dir()).collect();
    assert!(leftovers.is_empty(), "no partial files: {leftovers:?}");
}

#[tokio::test(flavor = "multi_thread")]
async fn the_update_policy_installs_announces_or_waits() {
    let bench = bench("policy").await;
    let mut notices = client(&bench.server, &["engine.update_available"]).await;
    let mut settings = bench.service.settings();
    bench.publish("158.0.8127.103");
    settings.engine_updates = UpdatePolicy::Off;
    bench
        .service
        .set_settings(settings.clone())
        .expect("settings");
    assert_eq!(
        lb_service::updates::apply_policy(&bench.service).await,
        Ok(None)
    );
    settings.engine_updates = UpdatePolicy::Notify;
    bench
        .service
        .set_settings(settings.clone())
        .expect("settings");
    let announced = lb_service::updates::apply_policy(&bench.service)
        .await
        .expect("check");
    assert_eq!(announced.map(|v| v.0), Some("158.0.8127.103".into()));
    assert_eq!(
        notices.receive().await["params"]["version"],
        "158.0.8127.103"
    );
    assert!(bench.service.runtime.engines_in_use().is_empty());
    settings.engine_updates = UpdatePolicy::Auto;
    bench.service.set_settings(settings).expect("settings");
    lb_service::updates::apply_policy(&bench.service)
        .await
        .expect("install");
    let mut calls = client(&bench.server, &[]).await;
    let list = ok(&mut calls, 1, "engines.list", json!({})).await;
    assert_eq!(list["engines"][0]["version"], "158.0.8127.103");
    assert_eq!(
        lb_service::updates::apply_policy(&bench.service).await,
        Ok(None),
        "nothing newer"
    );
}
