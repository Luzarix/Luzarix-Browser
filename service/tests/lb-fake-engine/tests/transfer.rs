//! Profile transfer between two services (two data folders, two transfer keys) through the API, on fake-engine
//! hosts: a running profile is not exported, a handed-over profile does not start until reclaimed, the recipient
//! gets the same `profile.json` and data files and runs the profile, a third manager cannot open the file.

mod support;

use std::path::{Path, PathBuf};
use std::time::Duration;

use serde_json::{Value, json};
use support::{Client, client, service, wait_states};

fn copy_tree(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).expect("folder");
    for entry in std::fs::read_dir(from)
        .expect("fixture")
        .filter_map(Result::ok)
    {
        let target = to.join(entry.file_name());
        if entry.file_type().expect("type").is_dir() {
            copy_tree(&entry.path(), &target);
        } else {
            std::fs::copy(entry.path(), target).expect("copy");
        }
    }
}

fn fixture() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../fixtures/profiles/shop/user-data")
}

async fn ok(calls: &mut Client, id: u64, method: &str, params: Value) -> Value {
    calls
        .send(json!({"jsonrpc": "2.0", "id": id, "method": method, "params": params}))
        .await;
    let answer = calls.receive_within(Duration::from_secs(60)).await;
    assert!(answer.get("result").is_some(), "{method}: {answer}");
    answer["result"].clone()
}

async fn failed(calls: &mut Client, id: u64, method: &str, params: Value) -> String {
    calls
        .send(json!({"jsonrpc": "2.0", "id": id, "method": method, "params": params}))
        .await;
    let answer = calls.receive_within(Duration::from_secs(60)).await;
    answer["error"]["data"]["kind"]
        .as_str()
        .unwrap_or_else(|| panic!("{method} should fail: {answer}"))
        .to_string()
}

async fn run_and_stop(events: &mut Client, calls: &mut Client, id: u64, profile: &str) {
    ok(calls, id, "profiles.start", json!({"profile": profile})).await;
    wait_states(events, "running", 1, Duration::from_secs(30)).await;
    ok(calls, id + 1, "profiles.stop", json!({"profile": profile})).await;
}

#[tokio::test(flavor = "multi_thread")]
async fn a_profile_moves_to_another_manager() {
    let (sender, sender_server) = service("transfer-sender");
    let (recipient, recipient_server) = service("transfer-recipient");
    let mut events = client(&sender_server, &["profile.state"]).await;
    let mut calls = client(&sender_server, &[]).await;
    let mut there = client(&recipient_server, &[]).await;
    let mut there_events = client(&recipient_server, &["profile.state"]).await;
    let created = ok(
        &mut calls,
        1,
        "profiles.create",
        json!({"meta": {"name": "Shop"}}),
    )
    .await;
    let id = created["profile"]["id"].as_str().expect("id").to_string();
    let profile_id = lb_profile_schema::ProfileId(id.parse().expect("uuid"));
    copy_tree(&fixture(), &sender.layout.user_data(&profile_id));
    let code = ok(&mut there, 2, "transfer.identity", json!({})).await["recipient_code"].clone();
    let file = sender.layout.root().join("shop.lbprofile");
    let export = json!({"profiles": ["Shop"], "to": file.to_string_lossy(), "protect": {"recipients": [code]}});
    ok(&mut calls, 3, "profiles.start", json!({"profile": "Shop"})).await;
    wait_states(&mut events, "running", 1, Duration::from_secs(30)).await;
    assert_eq!(
        failed(&mut calls, 4, "profiles.export", export.clone()).await,
        "invalid_state",
        "a running profile stays"
    );
    ok(&mut calls, 5, "profiles.stop", json!({"profile": "Shop"})).await;
    let written = ok(&mut calls, 6, "profiles.export", export).await;
    assert_eq!(written["profiles"], 1);
    assert_eq!(
        failed(&mut calls, 7, "profiles.start", json!({"profile": "Shop"})).await,
        "invalid_state",
        "handed over"
    );
    receive(&mut there, &file, (&sender.layout, &recipient.layout), &id).await;
    run_and_stop(&mut there_events, &mut there, 10, "Shop").await;
    compared(&mut there).await;
    ok(
        &mut calls,
        12,
        "profiles.reclaim",
        json!({"profile": "Shop"}),
    )
    .await;
    run_and_stop(&mut events, &mut calls, 13, "Shop").await;
    a_stranger_cannot_open(&file).await;
}

/// The recipient previews and imports the file; it gets the same files.
async fn receive(
    there: &mut Client,
    file: &Path,
    layouts: (&lb_store::StoreLayout, &lb_store::StoreLayout),
    id: &str,
) {
    let preview = ok(
        there,
        8,
        "profiles.import_preview",
        json!({"path": file.to_string_lossy()}),
    )
    .await;
    assert_eq!(preview["profiles"][0]["name"], "Shop");
    assert_eq!(preview["sender"]["known"], false);
    let imported = ok(
        there,
        9,
        "profiles.import",
        json!({"path": file.to_string_lossy()}),
    )
    .await;
    assert_eq!(imported["profiles"][0]["id"], id);
    let profile_id = lb_profile_schema::ProfileId(id.parse().expect("uuid"));
    same_files(layouts.0, layouts.1, &profile_id);
}

/// The first start of the imported profile leaves its comparison in `profiles.get`.
async fn compared(there: &mut Client) {
    for attempt in 0..100 {
        let got = ok(
            there,
            30 + attempt,
            "profiles.get",
            json!({"profile": "Shop"}),
        )
        .await;
        if got["continuity"]["differences"].is_array() {
            return;
        }
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
    panic!("no continuity report");
}

async fn a_stranger_cannot_open(file: &Path) {
    let (_stranger, stranger_server) = service("transfer-stranger");
    let mut stranger = client(&stranger_server, &[]).await;
    let refused = failed(
        &mut stranger,
        20,
        "profiles.import",
        json!({"path": file.to_string_lossy()}),
    )
    .await;
    assert_eq!(refused, "transfer_rejected");
}

fn same_files(
    from: &lb_store::StoreLayout,
    to: &lb_store::StoreLayout,
    id: &lb_profile_schema::ProfileId,
) {
    let read = |path: PathBuf| {
        std::fs::read(&path).unwrap_or_else(|_| panic!("{} missing", path.display()))
    };
    assert_eq!(
        read(from.profile_file(id)),
        read(to.profile_file(id)),
        "the same profile.json"
    );
    for relative in [
        "Default/Preferences",
        "Default/Local Storage/leveldb/000003.log",
        "Default/Sessions/Session_13377734612000000",
        "Default/IndexedDB/https_web.example.com_0.indexeddb.leveldb/000005.ldb",
    ] {
        assert_eq!(
            read(from.user_data(id).join(relative)),
            read(to.user_data(id).join(relative)),
            "{relative}"
        );
    }
    assert!(
        !to.user_data(id)
            .join("Default/Cache/Cache_Data/f_000001")
            .exists(),
        "caches stay home"
    );
}
