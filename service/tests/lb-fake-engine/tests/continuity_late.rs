//! A transferred profile whose first run ends before the engine could say what it has: the digest that the stop takes
//! is compared instead, and nothing is called complete without one. In a process of its own: the fault is a variable.

mod support;

use std::time::Duration;

use serde_json::{Value, json};
use support::{Client, client, service, wait_states};

async fn ok(calls: &mut Client, id: u64, method: &str, params: Value) -> Value {
    calls
        .send(json!({"jsonrpc": "2.0", "id": id, "method": method, "params": params}))
        .await;
    let answer = calls.receive_within(Duration::from_secs(60)).await;
    assert!(answer.get("result").is_some(), "{method}: {answer}");
    answer["result"].clone()
}

#[tokio::test(flavor = "multi_thread")]
async fn a_first_run_that_ends_at_once_is_compared_at_its_end() {
    // SAFETY of the test process: set before any host starts, and this is its only test.
    unsafe { std::env::set_var("LB_FAKE_ENGINE_FAULT", "late-digest") };
    let (sender, server) = service("late-digest-sender");
    let (recipient, other) = service("late-digest-recipient");
    let (mut from, mut to) = (client(&server, &[]).await, client(&other, &[]).await);
    let mut events = client(&other, &["profile.state"]).await;
    let mut states = client(&server, &["profile.state"]).await;
    let shop = json!({"profile": "Shop"});
    let made = json!({"meta": {"name": "Shop"}});
    ok(&mut from, 1, "profiles.create", made).await;
    ok(&mut from, 2, "profiles.start", shop.clone()).await;
    wait_states(&mut states, "running", 1, Duration::from_secs(30)).await;
    ok(&mut from, 3, "profiles.stop", shop.clone()).await;

    let code = ok(&mut to, 1, "transfer.identity", json!({})).await["recipient_code"].clone();
    let file = sender.layout.root().join("shop.lbprofile");
    let file = file.to_string_lossy();
    let export = json!({"profiles": ["Shop"], "to": file, "protect": {"recipients": [code]}, "mode": "move"});
    ok(&mut from, 4, "profiles.export", export).await;
    let import = json!({"path": file, "on_conflict": "update"});
    ok(&mut to, 2, "profiles.import", import).await;

    let id = recipient.profiles.resolve("Shop").expect("profile");
    let folder = recipient.layout.profile(&id);
    ok(&mut to, 3, "profiles.start", shop.clone()).await;
    wait_states(&mut events, "running", 1, Duration::from_secs(30)).await;
    tokio::time::sleep(Duration::from_millis(300)).await;
    assert!(
        !folder.join("continuity.json").exists(),
        "nothing is known without a digest"
    );
    ok(&mut to, 4, "profiles.stop", shop.clone()).await;
    let told = ok(&mut to, 5, "profiles.get", shop).await;
    assert_eq!(told["continuity"], json!({"differences": []}), "{told}");
    assert!(!folder.join("expected-digest.json").exists());
}
