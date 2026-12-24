//! A frame delivery belongs to the connection that opened it: it ends with that connection, and a delivery of
//! another connection goes on.

#![cfg(windows)]

mod support;

use std::time::Duration;

use lb_frames::FrameReader;
use serde_json::{Value, json};
use support::{Client, client, service, wait_states};

/// Opens a delivery of profile `F` and returns the name of its ring.
async fn open(client: &mut Client) -> String {
    let answer: Value = client
        .call(5, "frames.open", json!({"profile": "F", "kind": "ring"}))
        .await;
    let name = answer["result"]["name"].as_str();
    name.unwrap_or_else(|| panic!("no ring: {answer}")).into()
}

/// Whether the ring is written (the name is gone with its writer).
fn written(ring: &str) -> bool {
    FrameReader::open(ring).is_ok_and(|reader| !reader.closed())
}

#[tokio::test(flavor = "multi_thread")]
async fn a_delivery_ends_with_its_connection() {
    let (_service, server) = service("frame-deliveries");
    let mut events = client(&server, &["profile.state"]).await;
    let mut staying = client(&server, &[]).await;
    let mut leaving = client(&server, &[]).await;
    staying
        .call(1, "profiles.create", json!({"meta": {"name": "F"}}))
        .await;
    staying
        .call(2, "profiles.start", json!({"profile": "F"}))
        .await;
    wait_states(&mut events, "running", 1, Duration::from_secs(60)).await;

    let kept = open(&mut staying).await;
    let left = open(&mut leaving).await;
    assert!(written(&kept) && written(&left));

    drop(leaving);
    for _ in 0..100 {
        if !written(&left) {
            break;
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    assert!(!written(&left), "the delivery of a client that is gone");
    assert!(written(&kept), "the delivery of the client that stays");
}
