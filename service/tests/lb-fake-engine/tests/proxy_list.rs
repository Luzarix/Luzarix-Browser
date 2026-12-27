//! Every program that shows the list of proxies hears of a change another one made: `proxy.changed`.

mod support;

use std::time::Duration;

use serde_json::{Value, json};
use support::{Client, client, service};

/// The next event says that `by` changed the list, and nothing else was announced.
async fn heard(events: &mut Client, by: &Value) {
    let event = events.receive_within(Duration::from_secs(5)).await;
    assert_eq!(event["method"], "proxy.changed", "{event}");
    assert_eq!(&event["params"]["by"], by);
    let more = events.try_receive_within(Duration::from_millis(200)).await;
    assert_eq!(more, None);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_change_of_the_list_is_announced_to_everybody() {
    let (_service, server) = service("proxy-list");
    let mut events = client(&server, &["proxy.*"]).await;
    let mut calls = client(&server, &[]).await;
    let url = "socks5://192.0.2.1:1080";
    let added = calls.call(1, "proxies.add", json!({"url": url})).await;
    let first = events.receive_within(Duration::from_secs(5)).await;
    assert_eq!(first["method"], "proxy.changed", "{first}");
    let by = first["params"]["by"].clone();
    assert!(by.is_string());
    let id = added["result"]["id"].clone();
    calls
        .call(2, "proxies.update", json!({"proxy": id, "name": "Berlin"}))
        .await;
    heard(&mut events, &by).await;
    let lines = format!("{url}\n192.0.2.2:8080\n");
    calls
        .call(3, "proxies.import", json!({"text": lines}))
        .await;
    heard(&mut events, &by).await;
    let profile = json!({"meta": {"name": "shop"}, "proxy_url": "http://192.0.2.3:8080"});
    let created = calls.call(4, "profiles.create", profile).await;
    assert!(created["result"]["profile"]["network"]["proxy"].is_string());
    heard(&mut events, &by).await;
    calls.call(5, "proxies.delete", json!({"proxy": id})).await;
    heard(&mut events, &by).await;
    let nothing = calls
        .call(6, "proxies.import", json!({"text": "192.0.2.2:8080"}))
        .await;
    assert_eq!(nothing["result"]["added"], json!([]));
    assert_eq!(
        events.try_receive_within(Duration::from_millis(200)).await,
        None
    );
}
