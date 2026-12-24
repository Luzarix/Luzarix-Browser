//! A network listener on loopback and its WebSocket clients for tests. Nothing here listens beyond loopback: the
//! system's firewall would ask the person at the computer.

#![allow(dead_code, unreachable_pub)]

use std::net::{Ipv4Addr, SocketAddr};
use std::time::Duration;

use futures_util::{SinkExt, StreamExt};
use lb_server::network::AccessToken;
use lb_server::{Limits, NetworkAccess, NetworkSettings, Server};
use serde_json::{Value, json};
use tokio::net::TcpStream;
use tokio_tungstenite::WebSocketStream;
use tokio_tungstenite::tungstenite::client::IntoClientRequest;
use tokio_tungstenite::tungstenite::protocol::frame::coding::CloseCode;
use tokio_tungstenite::tungstenite::{Error, Message};

/// The token of the listeners here.
pub const TOKEN: &str = "a-token-for-tests-3f9c";

/// Settings of a listener on a free loopback port.
pub fn settings() -> NetworkSettings {
    NetworkSettings {
        address: SocketAddr::from((Ipv4Addr::LOCALHOST, 0)),
        token: AccessToken::new(TOKEN),
        tls: None,
        origins: vec!["https://panel.example".into()],
        host_names: Vec::new(),
        limits: Limits::default(),
    }
}

/// `server` listening with `limits`.
pub async fn listening(server: &Server, limits: Limits) -> NetworkAccess {
    let settings = NetworkSettings {
        limits,
        ..settings()
    };
    server.listen(settings).await.expect("listen")
}

/// A WebSocket client.
pub struct Socket(pub WebSocketStream<TcpStream>);

/// Connects with extra request headers; the HTTP status when the request is refused.
pub async fn connect(address: SocketAddr, headers: &[(&'static str, &str)]) -> Result<Socket, u16> {
    let mut request = format!("ws://{address}/")
        .into_client_request()
        .expect("request");
    for (name, value) in headers {
        let value = value.parse().expect("header");
        request.headers_mut().insert(*name, value);
    }
    let stream = TcpStream::connect(address).await.expect("tcp");
    match tokio_tungstenite::client_async(request, stream).await {
        Ok((socket, _)) => Ok(Socket(socket)),
        Err(Error::Http(response)) => Err(response.status().as_u16()),
        // The listener closed the connection without a word.
        Err(_) => Err(0),
    }
}

/// `session.hello` with a token and events.
pub fn hello(token: Option<&str>, events: &[&str]) -> Value {
    let mut params = json!({"client": "net-test/1.0", "versions": ["1.0"], "events": events});
    if let Some(token) = token {
        params["token"] = json!(token);
    }
    json!({"jsonrpc": "2.0", "id": 0, "method": "session.hello", "params": params})
}

/// A client that said hello with the right token.
pub async fn client(access: &NetworkAccess, events: &[&str]) -> Socket {
    let mut socket = connect(access.address(), &[]).await.expect("connect");
    let answer = socket.ask(hello(Some(TOKEN), events)).await;
    assert_eq!(answer["result"]["version"], "1.0", "{answer}");
    socket
}

impl Socket {
    /// Sends a message.
    pub async fn send(&mut self, message: Value) {
        let text = Message::text(message.to_string());
        self.0.send(text).await.expect("send");
    }

    /// The next JSON message; `Err` with the close code when the connection ends (10 s at most).
    pub async fn receive(&mut self) -> Result<Value, Option<CloseCode>> {
        loop {
            let message = tokio::time::timeout(Duration::from_secs(10), self.0.next())
                .await
                .expect("a message within 10 s");
            match message {
                Some(Ok(Message::Text(text))) => {
                    return Ok(serde_json::from_str(text.as_str()).expect("json"));
                }
                Some(Ok(Message::Close(frame))) => return Err(frame.map(|frame| frame.code)),
                Some(Ok(_)) => {}
                Some(Err(_)) | None => return Err(None),
            }
        }
    }

    /// Sends a message and returns the next one.
    pub async fn ask(&mut self, message: Value) -> Value {
        self.send(message).await;
        self.receive().await.expect("an answer")
    }

    /// Calls a method and returns the response.
    pub async fn call(&mut self, id: u64, method: &str, params: Value) -> Value {
        self.ask(json!({"jsonrpc": "2.0", "id": id, "method": method, "params": params}))
            .await
    }
}
