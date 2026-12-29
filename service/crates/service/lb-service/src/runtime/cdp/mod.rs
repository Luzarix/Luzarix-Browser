//! DevTools endpoints of running profiles (`docs/reference/api.md`, "CDP"): Playwright, Puppeteer and the like connect to a
//! loopback WebSocket of the service, `/devtools/browser/<token>`; the engine itself listens on no port. Messages
//! are passed on unread ([`bridge`]), except `Browser.close`, which stops the profile cleanly.

mod bridge;

use std::collections::HashMap;
use std::net::SocketAddr;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use lb_api::ErrorKind;
use lb_control::cdp::CdpConnection;
use lb_profile_schema::ProfileId;
use serde_json::Value;
use tokio::sync::mpsc;

use super::streams::random_token;
use crate::errors::{ApiResult, error};
use crate::service::Service;

/// Bytes that may wait for a client that reads too slowly; then it is disconnected (Chrome's own limit).
const MAX_WAITING: usize = 256 * 1024 * 1024;

/// One connected client.
#[derive(Debug)]
struct Client {
    profile: ProfileId,
    /// Messages of the browser; dropping it disconnects the client.
    outgoing: mpsc::UnboundedSender<String>,
    /// Bytes in the queue.
    waiting: Arc<AtomicUsize>,
}

/// The endpoints and clients of the service, and their WebSocket listener.
#[derive(Debug, Default)]
pub(crate) struct CdpEndpoints {
    /// Token of each profile's endpoint.
    tokens: Mutex<HashMap<ProfileId, String>>,
    clients: Mutex<HashMap<CdpConnection, Client>>,
    listener: tokio::sync::Mutex<Option<SocketAddr>>,
    address: std::sync::OnceLock<SocketAddr>,
}

fn locked<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Opens the endpoint of a running profile (or finds it open); answers its URL.
pub(crate) async fn open(service: &Arc<Service>, id: &ProfileId) -> ApiResult<String> {
    let endpoints = &service.cdp;
    {
        let mut listener = endpoints.listener.lock().await;
        if listener.is_none() {
            let address = bridge::listen(Arc::downgrade(service))
                .await
                .map_err(|e| error(ErrorKind::Resource, format!("DevTools listener: {e}")))?;
            *listener = Some(address);
            let _ = endpoints.address.set(address);
        }
    }
    let token = random_token()?;
    locked(&endpoints.tokens).entry(*id).or_insert(token);
    endpoints
        .url(id)
        .ok_or_else(|| error(ErrorKind::InternalError, "the DevTools endpoint is gone"))
}

impl CdpEndpoints {
    /// The WebSocket URL of a profile's endpoint while it is open.
    pub(crate) fn url(&self, id: &ProfileId) -> Option<String> {
        let address = self.address.get()?;
        let tokens = locked(&self.tokens);
        let token = tokens.get(id)?;
        Some(format!("ws://{address}/devtools/browser/{token}"))
    }

    /// Closes a profile's endpoint and disconnects its clients.
    pub(crate) fn close(&self, id: &ProfileId) {
        locked(&self.tokens).remove(id);
        locked(&self.clients).retain(|_, client| client.profile != *id);
    }

    /// The profile a token opens.
    fn profile_of(&self, token: &str) -> Option<ProfileId> {
        locked(&self.tokens)
            .iter()
            .find(|(_, own)| own.as_str() == token)
            .map(|(id, _)| *id)
    }

    /// Adds a client; answers its connection, its queue and the count of bytes in it.
    fn join(&self, profile: ProfileId) -> (CdpConnection, Queue) {
        let connection = CdpConnection(uuid::Uuid::new_v4().simple().to_string());
        let (outgoing, messages) = mpsc::unbounded_channel();
        let waiting = Arc::new(AtomicUsize::new(0));
        let client = Client {
            profile,
            outgoing,
            waiting: waiting.clone(),
        };
        locked(&self.clients).insert(connection.clone(), client);
        (connection, Queue { messages, waiting })
    }

    fn leave(&self, connection: &CdpConnection) {
        locked(&self.clients).remove(connection);
    }

    /// Takes `cdp.message` and `cdp.closed` of an engine.
    pub(crate) fn deliver(&self, event: &str, mut params: Value) {
        let connection = CdpConnection(
            params["connection"]
                .as_str()
                .unwrap_or_default()
                .to_string(),
        );
        let mut clients = locked(&self.clients);
        let taken = match (event, params["message"].take(), clients.get(&connection)) {
            ("cdp.message", Value::String(message), Some(client)) => client.take(message),
            _ => false,
        };
        if !taken {
            clients.remove(&connection);
        }
    }
}

impl Client {
    /// Queues a message; false when the client is gone or too far behind.
    fn take(&self, message: String) -> bool {
        let size = message.len();
        let before = self.waiting.fetch_add(size, Ordering::AcqRel);
        before < MAX_WAITING && self.outgoing.send(message).is_ok()
    }
}

/// The browser's messages waiting for one client.
struct Queue {
    messages: mpsc::UnboundedReceiver<String>,
    waiting: Arc<AtomicUsize>,
}

impl Queue {
    /// The next message; `None` once the connection is over.
    async fn next(&mut self) -> Option<String> {
        let message = self.messages.recv().await?;
        self.waiting.fetch_sub(message.len(), Ordering::AcqRel);
        Some(message)
    }
}
