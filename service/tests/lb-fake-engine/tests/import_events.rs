//! What the clients of the recipient hear of an import: a new profile is `profile.added`, a newer revision of one
//! that is there is `profile.updated`, and a file with nothing newer says nothing.

mod support;

use std::time::Duration;

use serde_json::{Value, json};
use support::{Client, client, service};

const PASSWORD: &str = "correct horse battery";

async fn ok(calls: &mut Client, id: u64, method: &str, params: Value) -> Value {
    calls
        .send(json!({"jsonrpc": "2.0", "id": id, "method": method, "params": params}))
        .await;
    let answer = calls.receive_within(Duration::from_secs(60)).await;
    assert!(answer.get("result").is_some(), "{method}: {answer}");
    answer["result"].clone()
}

#[tokio::test(flavor = "multi_thread")]
async fn an_import_is_told_to_every_client() {
    let (sender, sender_server) = service("import-events-sender");
    let (_recipient, recipient_server) = service("import-events-recipient");
    let mut calls = client(&sender_server, &[]).await;
    let mut there = client(&recipient_server, &[]).await;
    let mut heard = client(&recipient_server, &["profile.added", "profile.updated"]).await;
    let file = sender.layout.root().join("shop.lbprofile");
    let path = file.to_string_lossy();
    let export = json!({"profiles": ["Shop"], "to": path, "mode": "copy", "protect": {"password": PASSWORD}});
    let import = json!({"path": path, "password": PASSWORD});
    let shop = json!({"meta": {"name": "Shop"}});
    ok(&mut calls, 1, "profiles.create", shop).await;
    ok(&mut calls, 2, "profiles.export", export).await;
    let first = ok(&mut there, 1, "profiles.import", import.clone()).await;
    let added = heard.receive_within(Duration::from_secs(10)).await;
    assert_eq!(added["method"], "profile.added", "{added}");
    assert_eq!(added["params"]["profile"], first["profiles"][0]);
    assert_eq!(added["params"]["by"], "hosts-test/1.0");

    let again = ok(&mut there, 2, "profiles.import", import.clone()).await;
    assert_eq!(again["profiles"], json!([]), "nothing newer in the file");

    let renamed = json!({"profile": "Shop", "meta": {"name": "Shop of May"}});
    ok(&mut calls, 3, "profiles.update", renamed).await;
    std::fs::remove_file(&file).expect("the first file");
    let export = json!({"profiles": ["Shop of May"], "to": path, "mode": "copy", "protect": {"password": PASSWORD}});
    ok(&mut calls, 4, "profiles.export", export).await;
    ok(&mut there, 3, "profiles.import", import).await;
    let updated = heard.receive_within(Duration::from_secs(10)).await;
    assert_eq!(updated["method"], "profile.updated", "{updated}");
    assert_eq!(updated["params"]["profile"]["name"], "Shop of May");
}
