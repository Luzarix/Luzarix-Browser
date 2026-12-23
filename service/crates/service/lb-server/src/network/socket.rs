//! The WebSocket form of the messages: one JSON message per text frame, control frames answered or used as signs of
//! life, close codes that tell why a connection ends.

use std::io;
use std::time::Duration;

use futures_util::stream::{SplitSink, SplitStream};
use futures_util::{SinkExt, StreamExt};
use tokio::io::{AsyncRead, AsyncWrite};
use tokio::time::timeout;
use tokio_tungstenite::WebSocketStream;
use tokio_tungstenite::tungstenite::protocol::frame::coding::CloseCode;
use tokio_tungstenite::tungstenite::protocol::{CloseFrame, WebSocketConfig};
use tokio_tungstenite::tungstenite::{Error, Message};

use crate::framing::{FrameError, MAX_MESSAGE};
use crate::transport::{End, Incoming, Outgoing};

/// A byte stream of a client, plain or TLS.
pub(crate) trait Bytes: AsyncRead + AsyncWrite + Send + Unpin {}

impl<S: AsyncRead + AsyncWrite + Send + Unpin> Bytes for S {}

/// The WebSocket of a client.
pub(crate) type Socket = WebSocketStream<Box<dyn Bytes>>;

/// The size limits of the API.
pub(crate) fn config() -> WebSocketConfig {
    let mut config = WebSocketConfig::default();
    config.max_message_size = Some(MAX_MESSAGE);
    config.max_frame_size = Some(MAX_MESSAGE);
    config
}

/// Messages of a client.
pub(crate) struct SocketReader {
    /// The socket's reading half.
    pub(crate) stream: SplitStream<Socket>,
    /// How long the client may send nothing, not even an answer to a ping.
    pub(crate) silence: Duration,
}

impl Incoming for SocketReader {
    async fn next(&mut self) -> Result<Option<Vec<u8>>, FrameError> {
        loop {
            let Ok(message) = timeout(self.silence, self.stream.next()).await else {
                return Ok(None);
            };
            return match message {
                Some(Ok(Message::Text(text))) => Ok(Some(text.as_bytes().to_vec())),
                // No JSON text: answered like any other message that is none.
                Some(Ok(Message::Binary(_))) => Ok(Some(Vec::new())),
                None => Ok(None),
                // Control frames; reading on sends the answer to a close frame, and then the messages end.
                Some(Ok(_)) => continue,
                Some(Err(Error::Capacity(_))) => Err(FrameError::TooLong),
                Some(Err(problem)) => Err(FrameError::Io(io::Error::other(problem))),
            };
        }
    }
}

/// Messages to a client.
pub(crate) struct SocketWriter(pub(crate) SplitSink<Socket, Message>);

impl Outgoing for SocketWriter {
    async fn send(&mut self, mut line: Vec<u8>) -> io::Result<()> {
        if line.last() == Some(&b'\n') {
            line.pop();
        }
        let text = String::from_utf8(line).map_err(io::Error::other)?;
        self.0
            .send(Message::text(text))
            .await
            .map_err(io::Error::other)
    }

    async fn ping(&mut self) -> io::Result<()> {
        self.0
            .send(Message::Ping(Default::default()))
            .await
            .map_err(io::Error::other)
    }

    async fn close(&mut self, end: End) {
        let (code, reason) = match end {
            End::Left => (CloseCode::Normal, ""),
            End::TooLong => (CloseCode::Size, "message over 4 MiB"),
            End::Refused => (CloseCode::Policy, "no valid session.hello"),
            End::Silent => (CloseCode::Policy, "no session.hello in time"),
            End::Revoked => (CloseCode::Policy, "the token was replaced"),
            End::Stopped => (CloseCode::Away, "the service stops listening"),
        };
        let frame = CloseFrame {
            code,
            reason: reason.into(),
        };
        let _ = self.0.send(Message::Close(Some(frame))).await;
    }
}
