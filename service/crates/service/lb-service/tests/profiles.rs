//! Profiles over the API: create, list, get, update, revisions, names, ownership, delete, clone.

mod support;

use lb_service::holds::Use;
use serde_json::json;
use support::{create_params, setup};

#[tokio::test]
async fn create_list_get_update() {
    let setup = setup("crud");
    let mut client = setup.client("lbctl", &[]).await;
    let created = client
        .call(1, "profiles.create", create_params("Shop-EU-014"))
        .await;
    let profile = &created["result"]["profile"];
    assert_eq!(profile["name"], "Shop-EU-014");
    assert_eq!(profile["device"]["os"]["name"], "windows");
    assert_eq!(created["result"]["creator"], "lbctl/1.0");
    let taken = client
        .call(2, "profiles.create", create_params("shop-eu-014"))
        .await;
    assert_eq!(taken["error"]["data"]["kind"], "conflict");
    let listed = client
        .call(3, "profiles.list", json!({"tags": ["test"]}))
        .await;
    assert_eq!(listed["result"]["total"], 1);
    assert_eq!(listed["result"]["profiles"][0]["status"], "stopped");
    let fetched = client
        .call(4, "profiles.get", json!({"profile": "SHOP-EU-014"}))
        .await;
    assert_eq!(fetched["result"]["profile"]["id"], profile["id"]);
    let update = json!({"profile": "Shop-EU-014", "if_revision": 1,
        "meta": {"name": "Shop-EU-014", "notes": "warm-up", "tags": ["test", "eu"]}});
    let updated = client.call(5, "profiles.update", update.clone()).await;
    assert_eq!(updated["result"]["profile"]["revision"], 2);
    assert_eq!(updated["result"]["profile"]["notes"], "warm-up");
    let stale = client.call(6, "profiles.update", update).await;
    assert_eq!(stale["error"]["data"]["kind"], "conflict");
}

#[tokio::test]
async fn fixed_fields_are_kept_sorted_once_and_replaced_whole() {
    let setup = setup("locks");
    let mut client = setup.client("manager", &[]).await;
    let mut given = create_params("Locked");
    given["locks"] = json!(["device.memory_gb", "device.gpu", "device.gpu"]);
    let created = client.call(1, "profiles.create", given).await;
    assert_eq!(
        created["result"]["profile"]["locks"],
        json!(["device.gpu", "device.memory_gb"])
    );
    let update = json!({"profile": "Locked",
        "locks": ["locale.timezone", "device.cpu.cores", "device.screens[0]", "device.cpu.cores"]});
    let updated = client.call(2, "profiles.update", update).await;
    assert_eq!(
        updated["result"]["profile"]["locks"],
        json!(["device.cpu.cores", "device.screens[0]", "locale.timezone"])
    );
    let cleared = client
        .call(
            3,
            "profiles.update",
            json!({"profile": "Locked", "locks": []}),
        )
        .await;
    assert!(cleared["result"]["profile"].get("locks").is_none());
    let malformed = client
        .call(
            4,
            "profiles.update",
            json!({"profile": "Locked", "locks": ["Device CPU"]}),
        )
        .await;
    assert_eq!(malformed["error"]["data"]["kind"], "invalid_params");
}

#[tokio::test]
async fn another_clients_profile_needs_force() {
    let setup = setup("force");
    let mut owner = setup.client("manager", &["profile.*"]).await;
    let mut other = setup.client("workflow-builder", &[]).await;
    owner
        .send(json!({"jsonrpc": "2.0", "id": 1, "method": "profiles.create", "params": create_params("Owned")}))
        .await;
    let messages = [owner.receive().await, owner.receive().await];
    assert!(
        messages.iter().any(|m| m["method"] == "profile.added"),
        "{messages:?}"
    );
    assert!(
        messages
            .iter()
            .any(|m| m["id"] == 1 && m.get("result").is_some()),
        "{messages:?}"
    );
    let refused = other
        .call(1, "profiles.delete", json!({"profile": "Owned"}))
        .await;
    assert_eq!(refused["error"]["data"]["kind"], "force_required");
    assert_eq!(refused["error"]["data"]["detail"], "manager/1.0");
    let forced = other
        .call(
            2,
            "profiles.delete",
            json!({"profile": "Owned", "force": true}),
        )
        .await;
    assert_eq!(forced["result"], json!({}));
    let removed = owner.receive().await;
    assert_eq!(removed["method"], "profile.removed");
    assert_eq!(removed["params"]["by"], "workflow-builder/1.0");
    let gone = owner
        .call(2, "profiles.get", json!({"profile": "Owned"}))
        .await;
    assert_eq!(gone["error"]["data"]["kind"], "not_found");
}

#[tokio::test]
async fn clones_get_their_own_id_and_optionally_a_fresh_seed() {
    let setup = setup("clone");
    let mut client = setup.client("lbctl", &[]).await;
    let source = client
        .call(1, "profiles.create", create_params("Source"))
        .await;
    let same = client
        .call(
            2,
            "profiles.clone",
            json!({"profile": "Source", "name": "Copy"}),
        )
        .await;
    let fresh = client
        .call(
            3,
            "profiles.clone",
            json!({"profile": "Source", "name": "Fresh", "fresh_fingerprint": true}),
        )
        .await;
    let seed = &source["result"]["profile"]["noise"]["seed"];
    assert_ne!(
        same["result"]["profile"]["id"],
        source["result"]["profile"]["id"]
    );
    assert_eq!(&same["result"]["profile"]["noise"]["seed"], seed);
    assert_ne!(&fresh["result"]["profile"]["noise"]["seed"], seed);
    let listed = client
        .call(4, "profiles.list", json!({"search": "o"}))
        .await;
    assert_eq!(
        listed["result"]["total"], 2,
        "Source and Copy contain an o: {listed}"
    );
    let all = client.call(5, "profiles.list", json!({})).await;
    assert_eq!(all["result"]["total"], 3);
}

/// What a site ties visits together by when they come from one address.
fn look(created: &serde_json::Value) -> String {
    let device = &created["result"]["profile"]["device"];
    let screen = &device["screens"][0];
    format!(
        "{} {} {} {} {} {} {}",
        device["cpu"]["cores"],
        screen["width"],
        screen["height"],
        screen["avail_height"],
        screen["dpr"],
        device["theme"],
        device["text_rendering"]
    )
}

/// What a site knows a device by from any address.
fn computer(created: &serde_json::Value) -> String {
    let device = &created["result"]["profile"]["device"];
    let screen = &device["screens"][0];
    format!(
        "{} {} {}x{}",
        device["gpu"]["set"], device["cpu"]["cores"], screen["width"], screen["height"]
    )
}

#[tokio::test]
async fn profiles_do_not_look_alike() {
    let setup = setup("looks");
    let mut client = setup.client("manager", &[]).await;
    let mut looks = std::collections::BTreeSet::new();
    let mut computers = std::collections::BTreeSet::new();
    for number in 1..=15 {
        let given = json!({"meta": {"name": format!("P{number}")}, "device": {"generate": {"os": "windows"}}});
        let created = client.call(number, "profiles.create", given).await;
        assert!(created["error"].is_null(), "{}", created["error"]);
        looks.insert(look(&created));
        computers.insert(computer(&created));
    }
    assert_eq!(looks.len(), 15, "{looks:#?}");
    assert_eq!(computers.len(), 15, "{computers:#?}");
}

#[tokio::test]
async fn files_in_use_are_not_deleted_copied_or_handed_over() {
    let setup = setup("in-use");
    let mut client = setup.client("lbctl", &[]).await;
    let created = client
        .call(1, "profiles.create", create_params("Held"))
        .await;
    let id = serde_json::from_value(created["result"]["profile"]["id"].clone()).expect("id");
    let hold = setup.service.registry.hold(&id, Use::Read).expect("hold");
    let removal = json!({"profile": "Held"});
    let refused = client.call(2, "profiles.delete", removal.clone()).await;
    assert_eq!(refused["error"]["data"]["kind"], "busy", "{refused}");
    let copy = json!({"profile": "Held", "name": "Beside a reader"});
    let copied = client.call(3, "profiles.clone", copy).await;
    assert_eq!(copied["result"]["profile"]["name"], "Beside a reader");
    drop(hold);
    let hold = setup.service.registry.hold(&id, Use::Change).expect("hold");
    let copy = json!({"profile": "Held", "name": "Beside a change"});
    let refused = client.call(4, "profiles.clone", copy).await;
    assert_eq!(refused["error"]["data"]["kind"], "busy", "{refused}");
    let to = std::env::temp_dir().join("lb-service-in-use.lbprofile");
    let export = json!({"profiles": ["Held"], "to": to, "protect": {"password": "of the test"}});
    let refused = client.call(5, "profiles.export", export).await;
    assert_eq!(refused["error"]["data"]["kind"], "busy", "{refused}");
    drop(hold);
    let removed = client.call(6, "profiles.delete", removal).await;
    assert_eq!(removed["result"], json!({}), "{removed}");
}
