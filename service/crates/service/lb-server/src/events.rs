//! Event fan-out: every connection gets the events it listed, through a bounded queue. A connection that does not
//! read loses events (counted) instead of slowing anyone down.

use std::collections::HashMap;
use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering};

use lb_api::session::EventFilter;
use lb_rpc::{Event, JsonRpcVersion, Notification};
use tokio::sync::mpsc;

use crate::framing::encode;
use crate::session::wants;

/// Queue length of one connection.
pub const QUEUE: usize = 1024;

struct Subscriber {
    filters: Vec<EventFilter>,
    sender: mpsc::Sender<Vec<u8>>,
}

/// Publishes events to the connections that want them.
#[derive(Default)]
pub struct EventHub {
    subscribers: Mutex<HashMap<u64, Subscriber>>,
    dropped: AtomicU64,
}

impl std::fmt::Debug for EventHub {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("EventHub")
            .field("dropped", &self.dropped())
            .finish()
    }
}

impl EventHub {
    /// Registers the outgoing queue of a connection with its filters.
    pub fn subscribe(
        &self,
        connection: u64,
        filters: Vec<EventFilter>,
        sender: mpsc::Sender<Vec<u8>>,
    ) {
        if let Ok(mut subscribers) = self.subscribers.lock() {
            subscribers.insert(connection, Subscriber { filters, sender });
        }
    }

    /// Forgets a connection.
    pub fn unsubscribe(&self, connection: u64) {
        if let Ok(mut subscribers) = self.subscribers.lock() {
            subscribers.remove(&connection);
        }
    }

    /// Sends an event to every connection that listed it.
    pub fn publish<E: Event>(&self, payload: &E) {
        self.publish_raw(E::NAME, serde_json::to_value(payload).unwrap_or_default());
    }

    /// Sends an event given by name and payload (events passed through from an engine).
    pub fn publish_raw(&self, name: &str, params: serde_json::Value) {
        let message = Notification {
            jsonrpc: JsonRpcVersion::Spec20,
            method: name.to_string(),
            params,
        };
        let line = encode(&message);
        let Ok(subscribers) = self.subscribers.lock() else {
            return;
        };
        for subscriber in subscribers.values().filter(|s| wants(&s.filters, name)) {
            if subscriber.sender.try_send(line.clone()).is_err() {
                self.dropped.fetch_add(1, Ordering::Relaxed);
            }
        }
    }

    /// Events lost to full or closed queues since the start.
    pub fn dropped(&self) -> u64 {
        self.dropped.load(Ordering::Relaxed)
    }
}
