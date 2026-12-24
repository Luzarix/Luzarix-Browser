//! Connected network clients: the same calls and events as over the local endpoint, except what is for programs on
//! this computer; limits on messages and calls; a client that takes nothing is given up.

mod support;

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};

use futures_util::SinkExt;
use lb_api::events::profile::ProfileRemoved;
use lb_api::methods::pages::open::PagesOpen;
use lb_api::methods::service::remote_access::{RemoteAccessToken, ServiceRemoteAccessToken};
use lb_api::methods::service::shutdown::ServiceShutdown;
use lb_api::session::ApiToken;
use lb_api::{ErrorKind, ErrorObject};
use lb_profile_schema::ProfileId;
use lb_rpc::Empty;
use lb_server::{HandlerFuture, Limits, MethodTable};
use serde_json::{Value, json};
use support::network::{client, connect, listening};
use support::{Client, server};
use tokio_tungstenite::tungstenite::Message;

fn removed() -> ProfileRemoved {
    ProfileRemoved {
        id: ProfileId(uuid::Uuid::nil()),
        by: None,
    }
}

/// Methods of this computer only, and one that is refused by its params; each says that it was reached.
fn table() -> MethodTable {
    let mut table = MethodTable::new();
    table.register::<ServiceShutdown, _, _>(|_, _| async { Ok(Empty {}) });
    table.register::<ServiceRemoteAccessToken, _, _>(|_, _| async {
        let token = ApiToken("the-secret".into());
        Ok(RemoteAccessToken { token })
    });
    table.register::<PagesOpen, _, _>(|_, _| async {
        Err(ErrorObject::new(ErrorKind::NotFound, "reached"))
    });
    table
}

#[tokio::test]
async fn events_come_over_the_network() {
    let (server, events) = server(MethodTable::new());
    let access = listening(&server, Limits::default()).await;
    let mut listener = client(&access, &["profile.*"]).await;
    events.publish(&removed());
    let event = listener.receive().await.expect("an event");
    assert_eq!(event["method"], "profile.removed");
}

#[tokio::test]
async fn what_is_for_this_computer_is_refused() {
    let (server, _) = server(table());
    let access = listening(&server, Limits::default()).await;
    let mut socket = connect(access.address(), &[]).await.expect("connect");
    let token = Some(support::network::TOKEN);
    let hello = socket.ask(support::network::hello(token, &[])).await;
    let methods = hello["result"]["methods"].to_string();
    assert!(methods.contains("pages.open") && !methods.contains("remote_access.token"));
    let refused = |answer: &Value| {
        answer["error"]["data"]["kind"] == "not_supported"
            && answer["error"]["data"]["detail"] == "local_only"
    };
    for method in ["service.shutdown", "service.remote_access.token"] {
        let answer = socket.call(1, method, json!({})).await;
        assert!(refused(&answer), "{method}: {answer}");
    }
    let page = json!({"profile": "Shop", "url": "https://example.com/"});
    let answer = socket.call(2, "pages.open", page).await;
    assert_eq!(answer["error"]["message"], "reached");
    // serde takes a struct as an array of its members as well.
    for params in [
        json!({"profile": "Shop", "url": "file:///C:/"}),
        json!(["Shop", "file:///C:/"]),
    ] {
        let answer = socket.call(3, "pages.open", params.clone()).await;
        assert!(refused(&answer), "{params}: {answer}");
    }
}

#[tokio::test]
async fn a_guessed_request_id_gives_no_local_answer() {
    let (server, _) = server(table());
    let access = listening(&server, Limits::default()).await;
    let request =
        |method: &str| json!({"jsonrpc": "2.0", "id": 1, "request_id": "op-1", "method": method});
    let mut local = Client::connect(&server, 1 << 16);
    local.hello(&[]).await;
    local.send(request("service.remote_access.token")).await;
    assert_eq!(local.receive().await["result"]["token"], "the-secret");
    let mut remote = client(&access, &[]).await;
    let answer = remote.ask(request("no.method")).await;
    assert_eq!(
        answer["error"]["data"]["kind"], "method_not_found",
        "{answer}"
    );
}

#[tokio::test]
async fn a_message_over_the_limit_ends_its_connection_only() {
    let (server, _) = server(table());
    let access = listening(&server, Limits::default()).await;
    let mut other = client(&access, &[]).await;
    let mut socket = client(&access, &[]).await;
    let large = Message::text("x".repeat(4 * 1024 * 1024 + 1));
    let _ = socket.0.send(large).await;
    // The refusal may be lost with the connection: the client is still sending.
    while socket.receive().await.is_ok() {}
    let answer = other.call(1, "no.method", json!({})).await;
    assert_eq!(answer["id"], 1);
    assert_eq!(access.clients(), 1);
}

#[tokio::test]
async fn a_client_that_takes_nothing_is_given_up() {
    let mut table = MethodTable::new();
    table.register_raw("test.large", |_, _| -> HandlerFuture {
        Box::pin(async { Ok(json!("x".repeat(60 * 1024))) })
    });
    let (server, _) = server(table);
    let limits = Limits {
        stall: Duration::from_millis(300),
        ..Limits::default()
    };
    let access = listening(&server, limits).await;
    let mut stuck = client(&access, &[]).await;
    // Far more than the system keeps for a client that does not read.
    for id in 0..400 {
        let call = json!({"jsonrpc": "2.0", "id": id, "method": "test.large"});
        let _ = stuck.0.send(Message::text(call.to_string())).await;
    }
    let mut active = client(&access, &[]).await;
    let answer = active.call(1, "no.method", json!({})).await;
    assert_eq!(answer["id"], 1, "nobody else waits");
    let deadline = Instant::now() + Duration::from_secs(10);
    while access.clients() > 1 {
        assert!(
            Instant::now() < deadline,
            "the stuck client is still served"
        );
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    drop(stuck);
}

#[tokio::test]
async fn calls_beyond_the_limit_wait_their_turn() {
    let (running, most) = (Arc::new(AtomicUsize::new(0)), Arc::new(AtomicUsize::new(0)));
    let mut table = MethodTable::new();
    let counters = (running, most.clone());
    table.register_raw("test.slow", move |_, _| -> HandlerFuture {
        let (running, most) = counters.clone();
        Box::pin(async move {
            most.fetch_max(running.fetch_add(1, Ordering::SeqCst) + 1, Ordering::SeqCst);
            tokio::time::sleep(Duration::from_millis(20)).await;
            running.fetch_sub(1, Ordering::SeqCst);
            Ok(json!({}))
        })
    });
    let (server, _) = server(table);
    let limits = Limits {
        calls: 3,
        ..Limits::default()
    };
    let access = listening(&server, limits).await;
    let mut socket = client(&access, &[]).await;
    for id in 0..12 {
        socket
            .send(json!({"jsonrpc": "2.0", "id": id, "method": "test.slow"}))
            .await;
    }
    for _ in 0..12 {
        assert_eq!(socket.receive().await.expect("answer")["result"], json!({}));
    }
    assert_eq!(most.load(Ordering::SeqCst), 3);
}
