//! Remote access as the settings say: off by default, on and off again, the token and the certificate of the
//! installation, what a network client may not set. Windows only: the secrets are protected with DPAPI.

#![cfg(windows)]

mod support;

use futures_util::{SinkExt, StreamExt};
use lb_service::remote_access;
use serde_json::{Value, json};
use support::{Client, Setup, setup};
use tokio::net::TcpStream;
use tokio_tungstenite::WebSocketStream;
use tokio_tungstenite::tungstenite::Message;

const STATUS: &str = "service.remote_access.status";
const TOKEN: &str = "service.remote_access.token";
const REPLACE: &str = "service.remote_access.replace_token";

struct Remote(WebSocketStream<TcpStream>);

impl Remote {
    /// Connects to `port` and says hello with `token`; also the answer.
    async fn connect(port: &Value, token: &Value) -> (Remote, Value) {
        let address = format!("127.0.0.1:{port}");
        let stream = TcpStream::connect(&address).await.expect("tcp");
        let (socket, _) = tokio_tungstenite::client_async(format!("ws://{address}/"), stream)
            .await
            .expect("WebSocket");
        let mut remote = Remote(socket);
        let params = json!({"client": "far/1.0", "versions": ["1.0"], "token": token});
        let hello = remote.call("session.hello", params).await;
        (remote, hello)
    }

    async fn call(&mut self, method: &str, params: Value) -> Value {
        let message = json!({"jsonrpc": "2.0", "id": 7, "method": method, "params": params});
        let text = Message::text(message.to_string());
        self.0.send(text).await.expect("send");
        let answer = self.0.next().await.expect("an answer").expect("message");
        serde_json::from_str(answer.to_text().expect("text")).expect("json")
    }

    async fn is_closed(&mut self) -> bool {
        matches!(self.0.next().await, Some(Ok(Message::Close(_))))
    }
}

async fn opened(name: &str) -> (Setup, Client) {
    let setup = setup(name);
    remote_access::open(&setup.service, setup.server.clone()).await;
    let client = setup.client("near", &[]).await;
    (setup, client)
}

/// Changes `remote_access` in the settings; the answer.
async fn set(near: &mut Client, access: Value) -> Value {
    let mut settings = result(near, "service.settings.get").await;
    settings["remote_access"] = access;
    let params = json!({"settings": settings});
    near.call(2, "service.settings.set", params).await
}

async fn result(near: &mut Client, method: &str) -> Value {
    near.call(1, method, json!({})).await["result"].clone()
}

#[tokio::test]
async fn off_until_the_user_turns_it_on() {
    let (setup, mut near) = opened("remote-off").await;
    let status = result(&mut near, STATUS).await;
    assert_eq!(status, json!({"enabled": false, "clients": 0}));
    assert!(!setup.service.remote_access.listening());
    set(&mut near, json!({"enabled": true})).await;
    assert!(setup.service.remote_access.listening());
    let listening = result(&mut near, STATUS).await["listening"].clone();
    assert_eq!(listening["address"], "127.0.0.1");
    assert!(listening["fingerprint"].is_null(), "no TLS on loopback");
    let token = result(&mut near, TOKEN).await["token"].clone();
    assert_eq!(token.as_str().map(str::len), Some(43));
    let (mut far, hello) = Remote::connect(&listening["port"], &token).await;
    assert_eq!(hello["result"]["client"], "far/1.0", "{hello}");
    let params = json!({"meta": {"name": "From afar"}});
    let created = far.call("profiles.create", params).await;
    assert_eq!(created["result"]["profile"]["name"], "From afar");
    assert_eq!(result(&mut near, STATUS).await["clients"], 1);
    set(&mut near, json!({"enabled": false})).await;
    assert!(!setup.service.remote_access.listening());
    assert!(far.is_closed().await);
    let address = format!("127.0.0.1:{}", listening["port"]);
    assert!(TcpStream::connect(address).await.is_err());
}

#[tokio::test]
async fn the_token_stays_until_it_is_replaced() {
    let (setup, mut near) = opened("remote-token").await;
    set(&mut near, json!({"enabled": true})).await;
    let first = result(&mut near, TOKEN).await["token"].clone();
    assert_eq!(result(&mut near, TOKEN).await["token"], first);
    let port = result(&mut near, STATUS).await["listening"]["port"].clone();
    let (mut far, _) = Remote::connect(&port, &first).await;
    let second = result(&mut near, REPLACE).await["token"].clone();
    assert_ne!(first, second);
    assert!(far.is_closed().await);
    let (_, refused) = Remote::connect(&port, &first).await;
    assert_eq!(refused["error"]["data"]["kind"], "unauthorized");
    let (_far, hello) = Remote::connect(&port, &second).await;
    assert!(hello["result"].is_object());
    let layout = &setup.service.layout;
    let token = second.as_str().expect("token").as_bytes();
    for file in [layout.service_settings(), layout.secrets()] {
        let bytes = std::fs::read(&file).expect("file");
        let shown = bytes.windows(token.len()).any(|part| part == token);
        assert!(!shown, "{} holds the token", file.display());
    }
}

#[tokio::test]
async fn a_network_client_does_not_change_who_may_connect() {
    let (_setup, mut near) = opened("remote-settings").await;
    set(&mut near, json!({"enabled": true})).await;
    let port = result(&mut near, STATUS).await["listening"]["port"].clone();
    let token = result(&mut near, TOKEN).await["token"].clone();
    let (mut far, _) = Remote::connect(&port, &token).await;
    let read = far.call("service.settings.get", json!({})).await;
    let settings = read["result"].clone();
    let wider = json!({"enabled": true, "all_interfaces": true});
    for (member, value) in [
        ("remote_access", wider),
        ("geoip_database", json!("C:\\geo.mmdb")),
    ] {
        let mut changed = settings.clone();
        changed[member] = value;
        let params = json!({"settings": changed});
        let answer = far.call("service.settings.set", params).await;
        let detail = &answer["error"]["data"]["detail"];
        assert_eq!(detail, "local_only", "{member}: {answer}");
    }
    let mut changed = settings.clone();
    changed["pool_size"] = json!(4);
    let params = json!({"settings": changed});
    let answer = far.call("service.settings.set", params).await;
    assert_eq!(answer["result"]["pool_size"], 4);
    for method in [TOKEN, REPLACE, "service.shutdown"] {
        let answer = far.call(method, json!({})).await;
        assert_eq!(answer["error"]["data"]["detail"], "local_only", "{method}");
    }
}

#[tokio::test]
async fn wrong_settings_are_refused_and_a_taken_port_is_told() {
    let (_setup, mut near) = opened("remote-wrong").await;
    for wrong in [
        json!({"enabled": true, "port": 0}),
        json!({"enabled": true, "all_interfaces": true, "address": "127.0.0.1"}),
        json!({"enabled": true, "origins": ["https://panel.example/path"]}),
    ] {
        let answer = set(&mut near, wrong.clone()).await;
        assert_eq!(answer["error"]["data"]["kind"], "invalid_params", "{wrong}");
    }
    let taken = tokio::net::TcpListener::bind(("127.0.0.1", 0))
        .await
        .expect("bind");
    let port = taken.local_addr().expect("address").port();
    set(&mut near, json!({"enabled": true, "port": port})).await;
    let status = result(&mut near, STATUS).await;
    assert_eq!(status["error"]["reason"], "port_in_use", "{status}");
    assert!(status["listening"].is_null());
    drop(taken);
    set(&mut near, json!({"enabled": false})).await;
    set(&mut near, json!({"enabled": true, "port": port})).await;
    let status = result(&mut near, STATUS).await;
    assert_eq!(status["listening"]["port"], port, "{status}");
    assert!(status["error"].is_null());
}
