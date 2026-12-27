//! Session rules, typed dispatch, request ids, pipelining and events.

mod support;

use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::Duration;

use lb_api::events::profile::ProfileRemoved;
use lb_api::methods::engines::check_updates::{EngineUpdates, EnginesCheckUpdates};
use lb_api::methods::service::shutdown::ServiceShutdown;
use lb_profile_schema::{ProfileId, Timestamp};
use lb_rpc::Empty;
use lb_server::MethodTable;
use serde_json::json;
use support::{Client, server};

fn table(counter: Arc<AtomicU32>) -> MethodTable {
    let mut table = MethodTable::new();
    table.register::<ServiceShutdown, _, _>(move |_, params| {
        let counter = counter.clone();
        async move {
            counter.fetch_add(1, Ordering::SeqCst);
            if params.stop_profiles {
                tokio::time::sleep(Duration::from_millis(300)).await
            }
            Ok(Empty {})
        }
    });
    table.register::<EnginesCheckUpdates, _, _>(|_, _| async {
        let checked_at = Timestamp(time::OffsetDateTime::UNIX_EPOCH);
        Ok(EngineUpdates {
            installed: None,
            installed_build: None,
            available: None,
            available_build: None,
            checked_at,
        })
    });
    table
}

#[tokio::test]
async fn the_first_request_must_be_hello_with_a_known_version() {
    let (server, _) = server(table(Arc::default()));
    let mut client = Client::connect(&server, 1 << 16);
    let first = client.call(1, "service.shutdown", json!({})).await;
    assert_eq!(first["error"]["data"]["kind"], "invalid_request");
    client
        .send(json!({"jsonrpc": "2.0", "id": 2, "method": "session.hello",
        "params": {"client": "test/1.0", "versions": ["9.0"], "events": []}}))
        .await;
    assert_eq!(
        client.receive().await["error"]["data"]["kind"],
        "incompatible"
    );
    let hello = client.hello(&[]).await;
    assert_eq!(hello["result"]["version"], "1.0");
    assert!(
        hello["result"]["methods"]
            .as_array()
            .expect("methods")
            .contains(&json!("service.shutdown"))
    );
}

#[tokio::test]
async fn params_are_typed_and_unknown_methods_named() {
    let (server, _) = server(table(Arc::default()));
    let mut client = Client::connect(&server, 1 << 16);
    client.hello(&[]).await;
    let bad = client
        .call(1, "service.shutdown", json!({"stop_profiles": "yes"}))
        .await;
    assert_eq!(bad["error"]["data"]["kind"], "invalid_params");
    assert_eq!(bad["error"]["code"], -32602);
    let unknown = client.call(2, "profiles.frobnicate", json!({})).await;
    assert_eq!(unknown["error"]["data"]["kind"], "method_not_found");
    let ok = client.call(3, "engines.check_updates", json!({})).await;
    assert_eq!(ok["result"]["checked_at"], "1970-01-01T00:00:00Z");
    client.send(json!({"not": "a request"})).await;
    assert_eq!(
        client.receive().await["error"]["data"]["kind"],
        "invalid_request"
    );
}

#[tokio::test]
async fn a_retried_request_id_is_answered_once() {
    let counter = Arc::new(AtomicU32::new(0));
    let (server, _) = server(table(counter.clone()));
    let mut client = Client::connect(&server, 1 << 16);
    client.hello(&[]).await;
    for id in [1, 2] {
        client.send(json!({"jsonrpc": "2.0", "id": id, "request_id": "op-1", "method": "service.shutdown",
            "params": {}})).await;
        let response = client.receive().await;
        assert_eq!(
            (response["id"].clone(), response["request_id"].clone()),
            (json!(id), json!("op-1"))
        );
    }
    assert_eq!(counter.load(Ordering::SeqCst), 1);
}

#[tokio::test]
async fn requests_are_pipelined() {
    let (server, _) = server(table(Arc::default()));
    let mut client = Client::connect(&server, 1 << 16);
    client.hello(&[]).await;
    client.send(json!({"jsonrpc": "2.0", "id": 1, "method": "service.shutdown", "params": {"stop_profiles": true}})).await;
    client
        .send(json!({"jsonrpc": "2.0", "id": 2, "method": "engines.check_updates"}))
        .await;
    assert_eq!(
        client.receive().await["id"],
        2,
        "the quick call must not wait for the slow one"
    );
    assert_eq!(client.receive().await["id"], 1);
}

fn removed() -> ProfileRemoved {
    ProfileRemoved {
        id: ProfileId(uuid::Uuid::nil()),
        by: None,
    }
}

#[tokio::test]
async fn events_reach_only_connections_that_listed_them() {
    let (server, events) = server(table(Arc::default()));
    let mut listener = Client::connect(&server, 1 << 16);
    let mut other = Client::connect(&server, 1 << 16);
    listener.hello(&["profile.*"]).await;
    other.hello(&["page.created"]).await;
    events.publish(&removed());
    let event = listener.receive().await;
    assert_eq!(event["method"], "profile.removed");
    let ok = other.call(1, "engines.check_updates", json!({})).await;
    assert_eq!(
        ok["id"], 1,
        "the other connection got no event before its answer"
    );
}

#[tokio::test]
async fn a_client_that_never_reads_blocks_nobody() {
    let (server, events) = server(table(Arc::default()));
    let mut stuck = Client::connect(&server, 1024);
    stuck.hello(&["profile.removed"]).await;
    let mut active = Client::connect(&server, 1 << 16);
    active.hello(&["profile.removed"]).await;
    let started = std::time::Instant::now();
    for _ in 0..50 {
        for _ in 0..100 {
            events.publish(&removed());
        }
        for _ in 0..100 {
            assert_eq!(active.receive().await["method"], "profile.removed");
        }
    }
    assert!(started.elapsed() < Duration::from_secs(5));
    assert!(events.dropped() > 0, "the stuck client's queue overflowed");
    let answer = active.call(9, "engines.check_updates", json!({})).await;
    assert_eq!(answer["id"], 9);
}

#[tokio::test]
async fn a_server_that_ends_answers_the_calls_that_run() {
    let (server, _) = server(table(Arc::default()));
    let (mut asks, mut waits) = (
        Client::connect(&server, 1 << 16),
        Client::connect(&server, 1 << 16),
    );
    asks.hello(&[]).await;
    waits.hello(&[]).await;
    asks.send(json!({"jsonrpc": "2.0", "id": 7, "method": "service.shutdown", "params": {"stop_profiles": true}}))
        .await;
    tokio::time::sleep(Duration::from_millis(50)).await;
    let begun = std::time::Instant::now();
    server.finish(Duration::from_secs(5)).await;
    let took = begun.elapsed();
    assert!(took > Duration::from_millis(150), "{took:?}");
    assert!(took < Duration::from_secs(4), "{took:?}");
    assert_eq!(server.connections(), 0);
    assert_eq!(asks.receive().await["id"], 7);
    assert!(waits.is_over().await);
}
