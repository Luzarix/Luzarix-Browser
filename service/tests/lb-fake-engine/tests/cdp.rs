//! The DevTools endpoint of a running profile (WU-B7-07) on the fake engine: a client connects by the URL of
//! `automation.cdp.enable`, its commands reach the engine whole whatever their length, answers come back; a wrong
//! token and a web page are refused; `automation.cdp.disable` disconnects; `Browser.close` stops the profile.

#![cfg(windows)]

mod support;

use std::time::Duration;

use futures_util::{SinkExt, StreamExt};
use serde_json::{Value, json};
use support::{Client, client, service, wait_states};
use tokio_tungstenite::tungstenite::Message;
use tokio_tungstenite::tungstenite::client::IntoClientRequest;

type Socket =
    tokio_tungstenite::WebSocketStream<tokio_tungstenite::MaybeTlsStream<tokio::net::TcpStream>>;

/// A running profile `P` with these automation settings: the server, a listener of states, a client for calls.
async fn running(test: &str, automation: Value) -> (lb_server::Server, Client, Client) {
    let (_service, server) = service(test);
    let mut events = client(&server, &["profile.state"]).await;
    let mut calls = client(&server, &[]).await;
    calls
        .call(
            1,
            "profiles.create",
            json!({"meta": {"name": "P"}, "automation": automation}),
        )
        .await;
    calls
        .call(2, "profiles.start", json!({"profile": "P"}))
        .await;
    wait_states(&mut events, "running", 1, Duration::from_secs(60)).await;
    (server, events, calls)
}

async fn url_of(calls: &mut Client) -> Value {
    let info = calls.call(3, "profiles.get", json!({"profile": "P"})).await;
    info["result"]["cdp_url"].clone()
}

async fn connect(url: &str) -> Socket {
    let connected = tokio_tungstenite::connect_async(url).await;
    connected.expect("the endpoint answers").0
}

/// Sends a command and waits for its answer (20 s at most).
async fn command(socket: &mut Socket, command: Value) -> Value {
    let sent = socket.send(Message::text(command.to_string())).await;
    sent.expect("the command is sent");
    match next(socket).await {
        Some(Message::Text(text)) => serde_json::from_str(text.as_str()).expect("json"),
        other => panic!("no answer: {other:?}"),
    }
}

/// The next message; `None` once the connection is over.
async fn next(socket: &mut Socket) -> Option<Message> {
    let message = tokio::time::timeout(Duration::from_secs(20), socket.next()).await;
    match message.expect("in time") {
        Some(Ok(Message::Close(_)) | Err(_)) | None => None,
        Some(Ok(message)) => Some(message),
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn a_client_drives_the_browser_by_the_url() {
    let (_server, _events, mut calls) = running("cdp-client", json!({})).await;
    assert_eq!(url_of(&mut calls).await, Value::Null, "off by default");
    let enabled = calls
        .call(4, "automation.cdp.enable", json!({"profile": "P"}))
        .await;
    let url = enabled["result"]["ws_url"]
        .as_str()
        .expect("a URL")
        .to_string();
    assert!(url.starts_with("ws://127.0.0.1:"), "{url}");
    assert_eq!(url_of(&mut calls).await, url);
    let mut socket = connect(&url).await;
    let version = command(
        &mut socket,
        json!({"id": 1, "method": "Browser.getVersion"}),
    )
    .await;
    assert_eq!(version["result"]["protocolVersion"], "1.3");
    // Longer than one part, with characters of several bytes at the seams.
    let long =
        json!({"id": 2, "method": "Page.setContent", "params": {"html": "я€".repeat(400_000)}});
    let answer = command(&mut socket, long.clone()).await;
    assert_eq!(answer["result"]["length"], long.to_string().len());
    let answer = command(&mut socket, json!({"id": 3, "method": "Fake.long"})).await;
    let data = answer["result"]["data"].as_str().expect("data");
    assert_eq!(data.len(), 3_000_000);
    let mut second = connect(&url).await;
    let own = command(&mut second, json!({"id": 1, "method": "A.b"})).await;
    assert_eq!(own["id"], 1, "clients have their own connections");
    calls
        .call(5, "automation.cdp.disable", json!({"profile": "P"}))
        .await;
    assert_eq!(next(&mut socket).await, None, "disabling disconnects");
    assert!(tokio_tungstenite::connect_async(&url).await.is_err());
}

#[tokio::test(flavor = "multi_thread")]
async fn strangers_and_web_pages_are_refused() {
    let (_server, _events, mut calls) = running("cdp-refused", json!({"cdp": true})).await;
    let url = url_of(&mut calls).await;
    let url = url.as_str().expect("open from the start").to_string();
    let wrong = format!("{}x", &url[..url.len() - 1]);
    assert!(tokio_tungstenite::connect_async(wrong).await.is_err());
    let mut page = url.as_str().into_client_request().expect("a request");
    let origin = "https://example.com".parse().expect("a header");
    page.headers_mut().insert("Origin", origin);
    assert!(tokio_tungstenite::connect_async(page).await.is_err());
    let mut socket = connect(&url).await;
    let hang_up = json!({"id": 1, "method": "Fake.hangUp"}).to_string();
    socket.send(Message::text(hang_up)).await.expect("sent");
    assert_eq!(next(&mut socket).await, None, "the browser ended it");
}

#[tokio::test(flavor = "multi_thread")]
async fn closing_the_browser_stops_the_profile() {
    let (_server, mut events, mut calls) = running("cdp-close", json!({"cdp": true})).await;
    let url = url_of(&mut calls).await;
    let mut socket = connect(url.as_str().expect("a URL")).await;
    let closed = command(&mut socket, json!({"id": 7, "method": "Browser.close"})).await;
    assert_eq!(closed, json!({"id": 7, "result": {}}));
    wait_states(&mut events, "stopped", 1, Duration::from_secs(30)).await;
    assert_eq!(url_of(&mut calls).await, Value::Null);
}
