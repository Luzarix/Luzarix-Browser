//! Who gets in over the network: the token, `Origin`, `Host`, TLS beyond loopback, the time and the number of tries.

mod support;

use std::net::Ipv4Addr;
use std::sync::Arc;
use std::time::{Duration, Instant};

use lb_server::network::AccessToken;
use lb_server::network::admission::MAX_FAILURES;
use lb_server::{EventHub, HandlerFuture, Limits, MethodTable, NetworkSettings, Server};
use serde_json::json;
use support::network::{TOKEN, client, connect, hello, listening, settings};
use support::server;
use tokio::io::AsyncReadExt;
use tokio::net::TcpStream;
use tokio_tungstenite::tungstenite::protocol::frame::coding::CloseCode;

fn quick() -> Limits {
    Limits {
        hello: Duration::from_millis(400),
        ..Limits::default()
    }
}

async fn settles(what: &str, mut done: impl FnMut() -> bool) {
    let deadline = Instant::now() + Duration::from_secs(5);
    while !done() {
        assert!(Instant::now() < deadline, "{what}");
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
}

#[tokio::test]
async fn the_token_opens_the_session() {
    let (server, _) = server(MethodTable::new());
    let access = listening(&server, Limits::default()).await;
    let mut socket = client(&access, &[]).await;
    assert_eq!((access.clients(), server.connections()), (1, 1));
    let unknown = socket.call(1, "profiles.frobnicate", json!({})).await;
    assert_eq!(unknown["error"]["data"]["kind"], "method_not_found");
    drop(socket);
    settles("the client is gone", || {
        access.clients() == 0 && server.connections() == 0
    })
    .await;
}

#[tokio::test]
async fn without_the_token_the_connection_ends() {
    let (server, _) = server(MethodTable::new());
    let access = listening(&server, Limits::default()).await;
    for (first, kind) in [
        (hello(None, &[]), "unauthorized"),
        (hello(Some(""), &[]), "unauthorized"),
        (hello(Some("a-token-for-tests-3f9d"), &[]), "unauthorized"),
        (
            json!({"jsonrpc": "2.0", "id": 1, "method": "service.info"}),
            "invalid_request",
        ),
        (json!({"no": "request"}), "invalid_request"),
    ] {
        let mut socket = connect(access.address(), &[]).await.expect("connect");
        let answer = socket.ask(first.clone()).await;
        assert_eq!(answer["error"]["data"]["kind"], kind, "{first}");
        assert_eq!(
            socket.receive().await,
            Err(Some(CloseCode::Policy)),
            "{first}"
        );
    }
    assert_eq!(access.clients(), 0);
}

#[tokio::test]
async fn an_address_that_keeps_guessing_is_not_heard() {
    let (server, _) = server(MethodTable::new());
    let access = listening(&server, Limits::default()).await;
    let mut connected = client(&access, &[]).await;
    for _ in 0..MAX_FAILURES {
        let mut socket = connect(access.address(), &[]).await.expect("connect");
        socket.ask(hello(Some("guess"), &[])).await;
        let _ = socket.receive().await;
    }
    assert_eq!(connect(access.address(), &[]).await.err(), Some(0));
    let answer = connected.call(1, "no.method", json!({})).await;
    assert_eq!(answer["id"], 1, "a connected client is not concerned");
}

#[tokio::test]
async fn foreign_pages_and_foreign_names_are_refused_before_the_token() {
    let (server, _) = server(MethodTable::new());
    let access = listening(&server, Limits::default()).await;
    let port = access.address().port();
    let refused = |status: u16| Some(status);
    for origin in [
        "https://evil.example",
        "null",
        &format!("http://127.0.0.1:{port}"),
    ] {
        let connection = connect(access.address(), &[("Origin", origin)]).await;
        assert_eq!(connection.err(), refused(403), "{origin}");
    }
    let rebound = format!("evil.example:{port}");
    let connection = connect(access.address(), &[("Host", &rebound)]).await;
    assert_eq!(connection.err(), refused(421));
    let page = [("Origin", "https://panel.example")];
    let mut allowed = connect(access.address(), &page).await.expect("connect");
    let answer = allowed.ask(hello(Some(TOKEN), &[])).await;
    assert_eq!(answer["result"]["version"], "1.0");
    // Refused requests are no guesses: a hostile page cannot lock the address out.
    for _ in 0..=MAX_FAILURES {
        let connection = connect(access.address(), &[("Origin", "https://evil.example")]).await;
        assert_eq!(connection.err(), refused(403));
    }
    assert!(connect(access.address(), &page).await.is_ok());
}

#[tokio::test]
async fn beyond_loopback_only_with_tls() {
    let (server, _) = server(MethodTable::new());
    for address in [Ipv4Addr::UNSPECIFIED, Ipv4Addr::new(192, 0, 2, 1)] {
        let settings = NetworkSettings {
            address: (address, 0).into(),
            ..settings()
        };
        let refused = server.listen(settings).await.expect_err("no TLS");
        assert_eq!(refused.kind(), std::io::ErrorKind::InvalidInput);
    }
}

#[tokio::test]
async fn who_says_nothing_is_not_waited_for() {
    let (server, _) = server(MethodTable::new());
    let access = listening(&server, quick()).await;
    let mut silent = TcpStream::connect(access.address()).await.expect("tcp");
    let mut buffer = [0u8; 16];
    let read = tokio::time::timeout(Duration::from_secs(5), silent.read(&mut buffer)).await;
    assert!(matches!(read.expect("closed in time"), Ok(0) | Err(_)));
    let mut no_hello = connect(access.address(), &[]).await.expect("connect");
    assert_eq!(no_hello.receive().await, Err(Some(CloseCode::Policy)));
    assert_eq!(server.connections(), 0);
}

#[tokio::test]
async fn a_replaced_token_ends_its_clients() {
    let (server, _) = server(MethodTable::new());
    let access = listening(&server, Limits::default()).await;
    let mut old = client(&access, &[]).await;
    access.replace_token(AccessToken::new("another-token"));
    assert_eq!(old.receive().await, Err(Some(CloseCode::Policy)));
    let mut socket = connect(access.address(), &[]).await.expect("connect");
    let answer = socket.ask(hello(Some(TOKEN), &[])).await;
    assert_eq!(answer["error"]["data"]["kind"], "unauthorized");
    let mut socket = connect(access.address(), &[]).await.expect("connect");
    let answer = socket.ask(hello(Some("another-token"), &[])).await;
    assert_eq!(answer["result"]["version"], "1.0");
}

#[tokio::test]
async fn a_running_call_does_not_hold_the_connection() {
    let mut table = MethodTable::new();
    table.register_raw("test.endless", |_, _| -> HandlerFuture {
        Box::pin(std::future::pending())
    });
    let (server, _) = server(table);
    let access = listening(&server, Limits::default()).await;
    let mut socket = client(&access, &[]).await;
    let endless = json!({"jsonrpc": "2.0", "id": 1, "method": "test.endless"});
    socket.send(endless).await;
    let answer = socket.call(2, "no.method", json!({})).await;
    assert_eq!(answer["id"], 2);
    let started = Instant::now();
    access.replace_token(AccessToken::new("another-token"));
    assert_eq!(socket.receive().await, Err(Some(CloseCode::Policy)));
    assert!(started.elapsed() < Duration::from_secs(1));
}

#[tokio::test]
async fn closing_disconnects_the_clients_and_frees_the_port() {
    let server = Server::new(
        "lbd/0.1.0",
        MethodTable::new(),
        Arc::new(EventHub::default()),
    );
    let access = listening(&server, Limits::default()).await;
    let address = access.address();
    let mut open = client(&access, &["profile.*"]).await;
    let mut waiting = connect(address, &[]).await.expect("connect");
    let started = Instant::now();
    access.close().await;
    assert!(
        started.elapsed() < Duration::from_secs(2),
        "{:?}",
        started.elapsed()
    );
    assert_eq!(open.receive().await, Err(Some(CloseCode::Away)));
    assert!(waiting.receive().await.is_err());
    assert_eq!(server.connections(), 0);
    let again = NetworkSettings {
        address,
        ..settings()
    };
    let access = server.listen(again).await.expect("the same port again");
    client(&access, &[]).await;
}
