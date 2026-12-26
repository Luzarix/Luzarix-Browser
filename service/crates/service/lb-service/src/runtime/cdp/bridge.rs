//! The WebSocket of DevTools clients: one loopback listener; a client's path holds the token of a profile. Text
//! messages go to the engine over `lbc/1` in their order, the engine's messages back.

use std::net::{Ipv4Addr, SocketAddr};
use std::sync::{Arc, Weak};

use futures_util::stream::{SplitSink, SplitStream};
use futures_util::{SinkExt, StreamExt};
use lb_control::cdp::{
    CdpClose, CdpConnection, CdpConnectionParams, CdpOpen, CdpSend, CdpSendParams, MAX_PART,
};
use lb_engine_link::EngineLink;
use lb_platform::sockets::next_client;
use lb_profile_schema::ProfileId;
use serde_json::{Value, json};
use tokio::net::{TcpListener, TcpStream};
use tokio_tungstenite::WebSocketStream;
use tokio_tungstenite::tungstenite::Message;
use tokio_tungstenite::tungstenite::handshake::server::{ErrorResponse, Request, Response};
use tokio_tungstenite::tungstenite::http::StatusCode;
use tokio_tungstenite::tungstenite::protocol::WebSocketConfig;

use super::Queue;
use crate::runtime::stop::stop;
use crate::service::Service;

type Socket = WebSocketStream<TcpStream>;

/// Longest message of a client (Chrome's own limit).
const MAX_MESSAGE: usize = 256 * 1024 * 1024;

/// Starts the listener on a free loopback port.
pub(super) async fn listen(service: Weak<Service>) -> std::io::Result<SocketAddr> {
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).await?;
    let address = listener.local_addr()?;
    tokio::spawn(async move {
        loop {
            let (socket, _) = next_client(&listener).await;
            tokio::spawn(serve(socket, service.clone()));
        }
    });
    Ok(address)
}

/// The profile a request may drive. A request of a web page (it carries an `Origin`) is refused as Chrome does.
fn find(service: &Weak<Service>, request: &Request) -> Option<ProfileId> {
    if request.headers().contains_key("origin") {
        return None;
    }
    let token = request.uri().path().strip_prefix("/devtools/browser/")?;
    service.upgrade()?.cdp.profile_of(token)
}

async fn serve(socket: TcpStream, service: Weak<Service>) {
    let _ = socket.set_nodelay(true);
    let mut found = None;
    let check = |request: &Request, response: Response| -> Result<Response, ErrorResponse> {
        found = find(&service, request);
        if found.is_some() {
            return Ok(response);
        }
        let mut refusal = ErrorResponse::new(Some("unknown address".into()));
        *refusal.status_mut() = StatusCode::FORBIDDEN;
        Err(refusal)
    };
    let mut config = WebSocketConfig::default();
    config.max_message_size = Some(MAX_MESSAGE);
    config.max_frame_size = Some(MAX_MESSAGE);
    let accepted =
        tokio_tungstenite::accept_hdr_async_with_config(socket, check, Some(config)).await;
    let (Ok(socket), Some(profile), Some(service)) = (accepted, found, service.upgrade()) else {
        return;
    };
    let Ok(link) = service.runtime.link(&profile) else {
        return;
    };
    let (connection, queue) = service.cdp.join(profile);
    let client = Connected {
        params: CdpConnectionParams {
            profile,
            connection: connection.clone(),
        },
        link,
    };
    client.run(&service, socket, queue).await;
    service.cdp.leave(&connection);
}

/// A client whose request was accepted.
struct Connected {
    params: CdpConnectionParams,
    link: EngineLink,
}

/// Why a client's side ended.
enum End {
    /// It disconnected, or the engine is gone.
    Left,
    /// It asked the browser to close (`Browser.close`), with this answer.
    Close(String),
}

impl Connected {
    async fn run(&self, service: &Arc<Service>, socket: Socket, mut queue: Queue) {
        let (mut to_client, from_client) = socket.split();
        if self.link.call::<CdpOpen>(&self.params).await.is_err() {
            let _ = to_client.close().await;
            return;
        }
        let end = tokio::select! {
            end = self.read(from_client) => end,
            () = write(&mut to_client, &mut queue) => End::Left,
        };
        if let End::Close(answer) = &end {
            let _ = to_client.send(Message::text(answer.clone())).await;
        }
        let _ = self.link.post::<CdpClose>(&self.params).await;
        let _ = to_client.close().await;
        if matches!(end, End::Close(_)) {
            let (service, id) = (service.clone(), self.params.profile);
            tokio::spawn(async move { stop(&service, &id, 30_000).await });
        }
    }

    /// Passes the client's messages to the engine until it leaves.
    async fn read(&self, mut from_client: SplitStream<Socket>) -> End {
        while let Some(Ok(message)) = from_client.next().await {
            let text = match &message {
                Message::Text(text) => text.as_str(),
                Message::Close(_) => return End::Left,
                _ => continue,
            };
            if let Some(answer) = close_request(text) {
                return End::Close(answer);
            }
            if self.send(text).await.is_err() {
                return End::Left;
            }
        }
        End::Left
    }

    async fn send(&self, text: &str) -> Result<(), lb_api::ErrorObject> {
        let mut rest = text;
        loop {
            let (part, next) = rest.split_at(rest.floor_char_boundary(MAX_PART));
            let params = CdpSendParams {
                profile: self.params.profile,
                connection: CdpConnection(self.params.connection.0.clone()),
                message: part.to_string(),
                more: !next.is_empty(),
            };
            self.link.post::<CdpSend>(&params).await?;
            if next.is_empty() {
                return Ok(());
            }
            rest = next;
        }
    }
}

/// Passes the browser's messages to the client until the connection is over.
async fn write(to_client: &mut SplitSink<Socket, Message>, queue: &mut Queue) {
    while let Some(message) = queue.next().await {
        if to_client.send(Message::text(message)).await.is_err() {
            return;
        }
    }
}

/// The answer to `Browser.close`: the service stops the profile itself, with its data flushed.
fn close_request(text: &str) -> Option<String> {
    if text.len() > 512 || !text.contains("Browser.close") {
        return None;
    }
    let message: Value = serde_json::from_str(text).ok()?;
    (message["method"] == "Browser.close")
        .then(|| json!({"id": message["id"], "result": {}}).to_string())
}
