//! Ending the download of an engine: whoever waits for it hears that, nothing of it stays, the next one goes through.

mod support;

use std::time::Duration;

use serde_json::json;
use support::client;
use support::engine_bench::{bench, ok, walk};
use support::releases::zip_name;

const VERSION: &str = "158.0.8127.100";

#[tokio::test(flavor = "multi_thread")]
async fn a_download_ends_when_it_is_cancelled() {
    let bench = bench("cancelled").await;
    let mut waiting = client(&bench.server, &[]).await;
    let mut calls = client(&bench.server, &[]).await;
    let idle = ok(&mut calls, 1, "engines.cancel_install", json!({})).await;
    assert_eq!(idle, json!({"cancelled": false}));

    bench.publish(VERSION);
    let zip = zip_name(VERSION, 1);
    let stalled = bench.channel.folder.join(format!("{zip}.stalled"));
    std::fs::write(&stalled, b"").expect("stall");
    waiting
        .send(json!({"jsonrpc": "2.0", "id": 2, "method": "engines.install", "params": {}}))
        .await;
    let part = format!("{zip}.part");
    let engines = bench.service.layout.engines();
    let arrives = || {
        walk(&engines)
            .iter()
            .any(|path| path.ends_with(&part) && path.metadata().is_ok_and(|m| m.len() > 0))
    };
    for _ in 0..200 {
        if arrives() {
            break;
        }
        tokio::time::sleep(Duration::from_millis(25)).await;
    }
    assert!(arrives(), "the download runs");

    let cancelled = ok(&mut calls, 3, "engines.cancel_install", json!({})).await;
    assert_eq!(cancelled, json!({"cancelled": true}));
    let answer = waiting.receive_within(Duration::from_secs(10)).await;
    assert_eq!(answer["error"]["data"]["kind"], "engine_unavailable");
    assert_eq!(answer["error"]["data"]["detail"], "cancelled", "{answer}");
    let left: Vec<_> = walk(&engines).into_iter().filter(|p| !p.is_dir()).collect();
    assert!(left.is_empty(), "no partial files: {left:?}");

    std::fs::remove_file(&stalled).expect("serve the rest");
    let installed = ok(&mut calls, 4, "engines.install", json!({})).await;
    assert_eq!(installed["version"], VERSION);
}
