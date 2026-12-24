//! On what terms a connection is served: the local endpoint asks nothing (its access list admits only the user), the
//! network asks for the token, keeps to limits and may end a connection.

use std::sync::Arc;
use std::time::Duration;

use tokio::sync::watch;

use crate::access::Access;
use crate::network::admission::Waiting;
use crate::network::token::AccessToken;
use crate::transport::End;

/// The terms of one connection.
#[derive(Debug)]
pub(crate) struct Terms {
    /// Where the client is.
    pub(crate) access: Access,
    /// The token it must present.
    pub(crate) token: Option<Arc<AccessToken>>,
    /// Limits of a network client.
    pub(crate) limits: Option<Limits>,
    /// Its place among the clients that have not said hello yet.
    pub(crate) waiting: Option<Waiting>,
    /// Ends the connection from outside.
    pub(crate) ending: Ending,
}

impl Terms {
    /// The local endpoint.
    pub(crate) fn local() -> Terms {
        Terms {
            access: Access::Local,
            token: None,
            limits: None,
            waiting: None,
            ending: Ending(None),
        }
    }
}

/// Limits of a network client.
#[derive(Debug, Clone, Copy)]
pub struct Limits {
    /// How long the TLS and WebSocket handshakes, and then `session.hello`, may take.
    pub hello: Duration,
    /// How often the service asks for a sign of life; a client silent for two and a half times as long is gone.
    pub beat: Duration,
    /// How long a client may take nothing of what it is sent (longer for a large message).
    pub stall: Duration,
    /// Calls of one client handled at once; the next ones wait unread.
    pub calls: usize,
}

impl Default for Limits {
    fn default() -> Limits {
        Limits {
            hello: Duration::from_secs(10),
            beat: Duration::from_secs(30),
            stall: Duration::from_secs(20),
            calls: 64,
        }
    }
}

impl Limits {
    /// How long sending `size` bytes may take: a line of 64 KiB/s is slow, not stuck.
    pub(crate) fn patience(&self, size: usize) -> Duration {
        self.stall + Duration::from_secs((size / (64 * 1024)) as u64)
    }

    /// How long a client may be silent.
    pub(crate) fn silence(&self) -> Duration {
        self.beat * 5 / 2
    }
}

/// Tells a connection that it has to end, and why.
#[derive(Debug, Clone)]
pub(crate) struct Ending(pub(crate) Option<watch::Receiver<Option<End>>>);

impl Ending {
    /// Why the connection ends, once that is known.
    pub(crate) fn known(&self) -> Option<End> {
        self.0.as_ref().and_then(|receiver| *receiver.borrow())
    }

    /// Returns when the connection has to end (never for a local one).
    pub(crate) async fn ended(&mut self) -> End {
        let Some(receiver) = &mut self.0 else {
            return std::future::pending().await;
        };
        match receiver.wait_for(Option::is_some).await {
            Ok(end) => end.unwrap_or(End::Stopped),
            Err(_) => End::Stopped,
        }
    }
}
