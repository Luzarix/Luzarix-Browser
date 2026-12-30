//! A profile that goes through Tor takes its way along to another manager and leaves through Tor there too.

mod support;

use lb_test_proxies::tor::Gate;
use serde_json::json;
use support::tor_bench::{LIMIT, bench};
use support::wait_states;

#[tokio::test(flavor = "multi_thread")]
async fn a_profile_moves_with_its_way_through_tor() {
    let mut here = bench("moves-from", Gate::Open).await;
    let mut there = bench("moves-to", Gate::Open).await;
    let way = json!({"tor": {"country": "US"}});
    here.create("Los Angeles", way.clone()).await;
    let code = there.call("transfer.identity", json!({})).await["recipient_code"].clone();
    let file = here.service.layout.root().join("los-angeles.lbprofile");
    let file = file.to_string_lossy();
    let export =
        json!({"profiles": ["Los Angeles"], "to": file, "protect": {"recipients": [code]}});
    here.call("profiles.export", export).await;

    let preview = there
        .call("profiles.import_preview", json!({"path": file}))
        .await;
    let text = preview.to_string();
    assert!(!text.contains("proxy_not_included"), "{text}");
    there.call("profiles.import", json!({"path": file})).await;
    let got = there
        .call("profiles.get", json!({"profile": "Los Angeles"}))
        .await;
    assert_eq!(got["profile"]["network"]["tor"], way["tor"], "{got}");
    there.start("Los Angeles").await;
    wait_states(&mut there.events, "running", 1, LIMIT).await;
    let all = there.network.seen.all();
    assert!(
        !all.is_empty() && all.iter().all(|seen| seen.contains("198.51.100.5")),
        "{all:?}"
    );
    there.stop("Los Angeles").await;
    assert!(here.network.seen.all().is_empty(), "it never ran here");
}
