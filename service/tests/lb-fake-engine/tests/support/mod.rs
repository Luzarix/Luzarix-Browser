//! A service whose engine is the fake engine binary, behind the real server, with in-memory clients.

#![allow(dead_code, unreachable_pub)]

mod client;
pub mod command_line;
pub mod contract;
pub mod engine_bench;
pub mod releases;
pub mod tor_bench;
pub mod update_server;
#[cfg(windows)]
pub mod webcodecs;

use std::sync::Arc;
use std::time::Duration;

pub use client::Client;
use lb_server::{EventHub, Server};
use lb_service::Service;
use lb_store::StoreLayout;
use serde_json::{Value, json};

/// A service on a fresh data folder named after the test, running the fake engine binary.
pub fn service(name: &str) -> (Arc<Service>, Server) {
    // SAFETY of the test process: set before any host starts; every test sets the same values. Profiles start
    // without geo lookups on the internet.
    unsafe {
        std::env::set_var(
            lb_engine_store::EXECUTABLE_OVERRIDE,
            env!("CARGO_BIN_EXE_lb-fake-engine"),
        );
        std::env::set_var(lb_service::runtime::geo::OFFLINE, "1");
    };
    let root = std::env::temp_dir().join(format!("lb-hosts-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    let events = Arc::new(EventHub::default());
    let (service, _) = Service::open(StoreLayout::new(root), events.clone()).expect("open");
    let server = Server::new("lbd/0.1.0", service.methods(), events);
    (service, server)
}

/// A client that said hello and listens to `events`.
pub async fn client(server: &Server, events: &[&str]) -> Client {
    let mut client = Client::connect(server, 1 << 22);
    client
        .send(json!({"jsonrpc": "2.0", "id": 0, "method": "session.hello",
        "params": {"client": "hosts-test/1.0", "versions": ["1.0"], "events": events}}))
        .await;
    let hello = client.receive().await;
    assert_eq!(hello["result"]["version"], "1.0");
    client
}

/// Waits until `count` events `profile.state` with `status` arrived; other messages are returned too.
pub async fn wait_states(
    client: &mut Client,
    status: &str,
    count: usize,
    limit: Duration,
) -> Vec<Value> {
    let deadline = tokio::time::Instant::now() + limit;
    let mut seen = Vec::new();
    let mut matching = 0;
    while matching < count {
        let left = deadline.saturating_duration_since(tokio::time::Instant::now());
        let message = client.try_receive_within(left).await;
        let Some(message) = message else {
            panic!(
                "only {matching} of {count} profiles reached {status} within {limit:?}; states seen: {}",
                state_histogram(&seen)
            );
        };
        if message["method"] == "profile.state" && message["params"]["status"] == status {
            matching += 1;
        }
        seen.push(message);
    }
    seen
}

/// How many `profile.state` events of each status came, e.g. `crashed 2, running 47, starting 50`.
fn state_histogram(messages: &[Value]) -> String {
    let mut counts = std::collections::BTreeMap::<String, usize>::new();
    for message in messages.iter().filter(|m| m["method"] == "profile.state") {
        let status = message["params"]["status"].as_str().unwrap_or("?");
        *counts.entry(status.to_owned()).or_default() += 1;
    }
    let mut text = counts
        .iter()
        .map(|(status, number)| format!("{status} {number}"))
        .collect::<Vec<_>>()
        .join(", ");
    let reasons: std::collections::BTreeSet<&str> = messages
        .iter()
        .filter_map(|message| message["params"]["error"].as_str())
        .collect();
    if !reasons.is_empty() {
        text.push_str(&format!("; reasons: {reasons:?}"));
    }
    text
}
