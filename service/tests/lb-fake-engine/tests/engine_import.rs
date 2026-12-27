//! An import whose profiles used a newer engine than the recipient has updates the engine first (sites must never
//! see Chrome get younger). This binary never sets `LB_ENGINE_EXECUTABLE`.

mod support;

use std::sync::Arc;

use lb_profile_schema::EngineVersion;
use lb_server::{EventHub, Server};
use lb_service::Service;
use lb_store::StoreLayout;
use serde_json::json;
use support::engine_bench::{Bench, bench, ok};
use support::releases::publish_now;
use support::{Client, client};

#[tokio::test(flavor = "multi_thread")]
async fn an_import_updates_an_older_engine_first() {
    let recipient = bench("import-engine").await;
    recipient.publish("158.0.8127.100");
    let mut there = client(&recipient.server, &[]).await;
    ok(
        &mut there,
        1,
        "engines.install",
        json!({"version": "158.0.8127.100"}),
    )
    .await;
    recipient.publish("158.0.8127.107");
    let file = exported_by_a_newer_sender(&recipient, &mut there).await;
    let preview = ok(
        &mut there,
        5,
        "profiles.import_preview",
        json!({"path": file.to_string_lossy()}),
    )
    .await;
    let keys: Vec<&str> = preview["warnings"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|w| w["message_key"].as_str())
        .collect();
    assert!(keys.contains(&"import.engine_update"), "{keys:?}");
    let imported = ok(
        &mut there,
        6,
        "profiles.import",
        json!({"path": file.to_string_lossy()}),
    )
    .await;
    assert_eq!(imported["engine_installed"], "158.0.8127.107", "{imported}");
}

#[tokio::test(flavor = "multi_thread")]
async fn an_import_on_a_computer_without_an_engine_gets_one_that_is_not_older() {
    let recipient = bench("import-first").await;
    let channel = &recipient.channel;
    recipient.publish("158.0.8127.100");
    publish_now(
        &channel.folder,
        &channel.base,
        "158.0.8127.107",
        1,
        "careful",
    );
    let mut there = client(&recipient.server, &[]).await;
    let file = exported_by_a_newer_sender(&recipient, &mut there).await;
    let from = json!({"path": file.to_string_lossy()});
    let imported = ok(&mut there, 6, "profiles.import", from).await;
    assert_eq!(imported["engine_installed"], "158.0.8127.107", "{imported}");
}

/// A sender whose profile already ran on engine .107 exports it to the recipient.
async fn exported_by_a_newer_sender(recipient: &Bench, there: &mut Client) -> std::path::PathBuf {
    let root = recipient
        .channel
        .folder
        .parent()
        .expect("root")
        .join("sender");
    let events = Arc::new(EventHub::default());
    let (sender, _) = Service::open(StoreLayout::new(&root), events.clone()).expect("sender");
    let server = Server::new("lbd/0.1.0", sender.methods(), events);
    let mut here = client(&server, &[]).await;
    ok(
        &mut here,
        2,
        "profiles.create",
        json!({"meta": {"name": "Newer"}}),
    )
    .await;
    let id = sender.profiles.resolve("Newer").expect("id");
    let (_, mut state) = sender.profiles.get(&id).expect("state");
    state.highest_engine = Some(EngineVersion("158.0.8127.107".into()));
    sender.profiles.write_state(&mut state).expect("write");
    let code = ok(there, 3, "transfer.identity", json!({})).await["recipient_code"].clone();
    let file = root.join("newer.lbprofile");
    let export = json!({"profiles": ["Newer"], "to": file.to_string_lossy(), "protect": {"recipients": [code]}});
    ok(&mut here, 4, "profiles.export", export).await;
    file
}
