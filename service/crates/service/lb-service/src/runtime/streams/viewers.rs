//! Viewers of WebSocket streams: one loopback listener for all streams; a viewer opens
//! `/streams/<stream>?token=<token>`, gets the newest `config`, then the units from the next key frame on. A viewer
//! that falls behind skips to the next key frame.

use std::collections::HashMap;
use std::net::{Ipv4Addr, SocketAddr};
use std::sync::{Arc, Mutex};

use futures_util::{SinkExt, StreamExt};
use lb_platform::sockets::next_client;
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::broadcast::error::RecvError;
use tokio_tungstenite::WebSocketStream;
use tokio_tungstenite::tungstenite::Message;
use tokio_tungstenite::tungstenite::handshake::server::{ErrorResponse, Request, Response};
use tokio_tungstenite::tungstenite::http::StatusCode;

use super::{Outgoing, StreamEntry};

type Entries = Arc<Mutex<HashMap<String, Arc<StreamEntry>>>>;

/// Starts the listener on a free loopback port.
pub(super) async fn listen(entries: Entries) -> std::io::Result<SocketAddr> {
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).await?;
    let address = listener.local_addr()?;
    tokio::spawn(async move {
        loop {
            let (socket, _) = next_client(&listener).await;
            tokio::spawn(serve(socket, entries.clone()));
        }
    });
    Ok(address)
}

/// The stream a request names, when its token matches.
fn find(entries: &Entries, request: &Request) -> Option<Arc<StreamEntry>> {
    let id = request.uri().path().strip_prefix("/streams/")?;
    let token = request
        .uri()
        .query()?
        .split('&')
        .find_map(|pair| pair.strip_prefix("token="))?;
    let entry = entries.lock().ok()?.get(id).cloned()?;
    (entry.token == token && entry.channel.is_some()).then_some(entry)
}

async fn serve(socket: TcpStream, entries: Entries) {
    let mut found = None;
    let check = |request: &Request, response: Response| -> Result<Response, ErrorResponse> {
        found = find(&entries, request);
        if found.is_some() {
            return Ok(response);
        }
        let mut refusal = ErrorResponse::new(Some("unknown stream or token".into()));
        *refusal.status_mut() = StatusCode::FORBIDDEN;
        Err(refusal)
    };
    let Ok(socket) = tokio_tungstenite::accept_hdr_async(socket, check).await else {
        return;
    };
    let Some(entry) = found else { return };
    let Some(receiver) = entry
        .channel
        .as_ref()
        .and_then(|weak| weak.upgrade())
        .map(|s| s.subscribe())
    else {
        return;
    };
    entry.joined();
    watch(socket, &entry, receiver).await;
    entry.left();
}

async fn watch(
    mut socket: WebSocketStream<TcpStream>,
    entry: &StreamEntry,
    mut receiver: tokio::sync::broadcast::Receiver<Outgoing>,
) {
    let cached = entry.config.lock().ok().and_then(|config| config.clone());
    if let Some(config) = cached
        && socket
            .send(Message::text(config.to_string()))
            .await
            .is_err()
    {
        return;
    }
    // Units are sent from a key frame on: a decoder cannot start elsewhere.
    let mut started = false;
    loop {
        tokio::select! {
            outgoing = receiver.recv() => {
                let message = match outgoing {
                    Ok(Outgoing::Text(text)) => Message::text(text.to_string()),
                    Ok(Outgoing::Binary { bytes, key }) => {
                        started |= key;
                        if !started {
                            continue;
                        }
                        Message::binary(bytes.to_vec())
                    }
                    Err(RecvError::Lagged(_)) => {
                        started = false;
                        entry.pump.request_key_frame();
                        continue;
                    }
                    Err(RecvError::Closed) => break,
                };
                if socket.send(message).await.is_err() {
                    return;
                }
            }
            incoming = socket.next() => match incoming {
                Some(Ok(Message::Close(_)) | Err(_)) | None => return,
                Some(Ok(_)) => {}
            },
        }
    }
    let _ = socket.close(None).await;
}
