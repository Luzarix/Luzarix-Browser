//! The link against the fake engine over an in-memory stream.

use lb_control::host::HostStats;
use serde_json::json;

#[tokio::test]
async fn hello_calls_and_events() {
    let (service_end, engine_end) = tokio::io::duplex(1 << 20);
    tokio::spawn(async move { lb_fake_engine::run(engine_end, "token-1").await });
    let (link, hello, mut events) = lb_engine_link::accept(service_end, "token-1", None)
        .await
        .expect("accept");
    assert_eq!(hello.engine_version.0, lb_fake_engine::FAKE_VERSION);
    let stats = link
        .call::<HostStats>(&lb_rpc::Empty {})
        .await
        .expect("stats");
    assert_eq!(stats.processes.len(), 1);
    let profile = "ef5c6bef-9be9-4a36-9a1d-515c8856ac5e";
    let unknown = link
        .call_raw("pages.list", json!({"profile": profile}))
        .await
        .expect_err("no context yet");
    assert_eq!(unknown.data.kind, lb_api::ErrorKind::NotFound);
    let _ = link
        .call_raw("host.shutdown", json!({"timeout_ms": 1000}))
        .await;
    assert!(
        events.recv().await.is_none(),
        "the channel closes after shutdown"
    );
}

#[tokio::test]
async fn a_wrong_token_is_refused() {
    let (service_end, engine_end) = tokio::io::duplex(1 << 16);
    tokio::spawn(async move { lb_fake_engine::run(engine_end, "real").await });
    assert!(
        lb_engine_link::accept(service_end, "expected", None)
            .await
            .is_err()
    );
}
