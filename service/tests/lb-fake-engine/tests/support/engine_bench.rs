//! A service with a test release channel: profiles run on engines installed from it (never `LB_ENGINE_EXECUTABLE`).

use std::sync::Arc;
use std::time::Duration;

use lb_engine_store::ReleaseChannel;
use lb_server::{EventHub, Server};
use lb_service::Service;
use lb_store::StoreLayout;
use serde_json::{Value, json};

use super::releases::{RELEASE_SEED, publish};
use super::update_server::UpdateServer;
use super::{Client, wait_states};

pub struct Bench {
    pub service: Arc<Service>,
    pub server: Server,
    pub channel: UpdateServer,
}

/// A bench on a fresh folder named after the test.
pub async fn bench(name: &str) -> Bench {
    // SAFETY of the test process: set before any host starts; every test sets the same value. No geo lookups on
    // the internet.
    unsafe { std::env::set_var(lb_service::runtime::geo::OFFLINE, "1") };
    let root = std::env::temp_dir().join(format!("lb-updates-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    let events = Arc::new(EventHub::default());
    let (service, _) =
        Service::open(StoreLayout::new(root.join("data")), events.clone()).expect("open");
    let channel = UpdateServer::start(root.join("channel")).await;
    let trusted = vec![lb_signing::public_key(&RELEASE_SEED)];
    service.updates.set_channel(Some(
        ReleaseChannel::new(&channel.channel_url(), trusted).expect("channel"),
    ));
    let server = Server::new("lbd/0.1.0", service.methods(), events);
    Bench {
        service,
        server,
        channel,
    }
}

impl Bench {
    /// Publishes a release signed with the test release key.
    pub fn publish(&self, version: &str) {
        publish(
            &self.channel.folder,
            &self.channel.base,
            version,
            1,
            &RELEASE_SEED,
        );
    }
}

/// Holds the engine of `version` halfway; the file that is returned lets it go on when it is removed.
pub fn stall(bench: &Bench, version: &str) -> std::path::PathBuf {
    let zip = super::releases::zip_name(version, 1);
    let stalled = bench.channel.folder.join(format!("{zip}.stalled"));
    std::fs::write(&stalled, b"").expect("stall");
    stalled
}

/// Calls and expects a result; installs may take a while in a debug build.
pub async fn ok(calls: &mut Client, id: u64, method: &str, params: Value) -> Value {
    let answer = call(calls, id, method, params).await;
    assert!(answer.get("result").is_some(), "{method}: {answer}");
    answer["result"].clone()
}

/// Calls and returns the answer.
pub async fn call(calls: &mut Client, id: u64, method: &str, params: Value) -> Value {
    calls
        .send(json!({"jsonrpc": "2.0", "id": id, "method": method, "params": params}))
        .await;
    calls.receive_within(Duration::from_secs(60)).await
}

/// Starts a profile, waits for `running` and returns `profiles.get`.
pub async fn running(events: &mut Client, calls: &mut Client, id: u64, profile: &str) -> Value {
    ok(calls, id, "profiles.start", json!({"profile": profile})).await;
    wait_states(events, "running", 1, Duration::from_secs(30)).await;
    ok(calls, id + 1, "profiles.get", json!({"profile": profile})).await
}

/// `engines.install` with `params` fails with a message containing `needle`.
pub async fn refused(calls: &mut Client, id: u64, params: Value, needle: &str) -> Value {
    let answer = call(calls, id, "engines.install", params).await;
    let message = answer["error"]["message"].as_str().unwrap_or_default();
    assert!(message.contains(needle), "{answer}");
    answer
}

/// Every path under `folder`.
pub fn walk(folder: &std::path::Path) -> Vec<std::path::PathBuf> {
    let entries = std::fs::read_dir(folder)
        .into_iter()
        .flatten()
        .filter_map(Result::ok);
    entries
        .flat_map(|e| {
            let p = e.path();
            let mut all = walk(&p);
            all.push(p);
            all
        })
        .collect()
}
