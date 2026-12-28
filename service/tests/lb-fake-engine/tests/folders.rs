//! A folder is renamed and removed while its profiles run: they go on, in the folder's place.

mod support;

use std::time::Duration;

use serde_json::json;
use support::engine_bench::ok;
use support::{client, service, wait_states};

#[tokio::test(flavor = "multi_thread")]
async fn running_profiles_go_with_their_folder() {
    let (service, server) = service("folder-running");
    let mut events = client(&server, &["profile.state", "profile.updated"]).await;
    let mut calls = client(&server, &[]).await;
    let meta = json!({"meta": {"name": "Shop", "folder": "Shops"}});
    ok(&mut calls, 1, "profiles.create", meta).await;
    ok(&mut calls, 2, "profiles.start", json!({"profile": "Shop"})).await;
    wait_states(&mut events, "running", 1, Duration::from_secs(30)).await;
    let rename = json!({"folder": "Shops", "name": "Stores"});
    let renamed = ok(&mut calls, 3, "folders.rename", rename).await;
    assert_eq!(renamed["profiles"], 1);
    let told = events.receive().await;
    assert_eq!(told["method"], "profile.updated");
    assert_eq!(told["params"]["profile"]["folder"], "Stores");
    assert_eq!(told["params"]["profile"]["status"], "running");
    ok(&mut calls, 4, "folders.delete", json!({"folder": "Stores"})).await;
    let shop = ok(&mut calls, 5, "profiles.get", json!({"profile": "Shop"})).await;
    assert_eq!(
        (&shop["status"], shop["profile"].get("folder")),
        (&json!("running"), None)
    );
    ok(&mut calls, 6, "profiles.stop", json!({"profile": "Shop"})).await;
    assert_eq!(service.running_count(), 0);
}
