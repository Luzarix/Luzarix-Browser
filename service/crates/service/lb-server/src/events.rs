//! Event fan-out: every connection gets the events it listed, through a bounded queue. A connection that does not
//! read loses events (counted) instead of slowing anyone down. A gated event (`network.request`) reaches a
//! connection only through a gate the connection opened by a call, which also looks at the event's payload.

use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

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

/// Decides, from its payload, whether a connection gets one gated event.
pub type Gate = Arc<dyn Fn(&serde_json::Value) -> bool + Send + Sync>;

/// The open gates of one gated event: by connection, then by key (a profile's id).
type Gates = HashMap<u64, HashMap<String, Gate>>;

/// Told the number of a connection that ended.
type Gone = Box<dyn Fn(u64) + Send + Sync>;

/// Publishes events to the connections that want them.
#[derive(Default)]
pub struct EventHub {
    subscribers: Mutex<HashMap<u64, Subscriber>>,
    gated: Mutex<HashMap<String, Gates>>,
    gone: Mutex<Vec<Gone>>,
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

    /// Forgets a connection and its gates.
    pub fn unsubscribe(&self, connection: u64) {
        if let Ok(mut subscribers) = self.subscribers.lock() {
            subscribers.remove(&connection);
        }
        if let Ok(mut gated) = self.gated.lock() {
            for gates in gated.values_mut() {
                gates.remove(&connection);
            }
        }
        if let Ok(gone) = self.gone.lock() {
            gone.iter().for_each(|tell| tell(connection));
        }
    }

    /// Calls `tell` whenever a connection has ended (on the runtime; it must not block).
    pub fn when_gone(&self, tell: impl Fn(u64) + Send + Sync + 'static) {
        if let Ok(mut gone) = self.gone.lock() {
            gone.push(Box::new(tell));
        }
    }

    /// Whether `connection` is there.
    pub fn connected(&self, connection: u64) -> bool {
        self.subscribers
            .lock()
            .is_ok_and(|subscribers| subscribers.contains_key(&connection))
    }

    /// Makes `event` gated: from now on it reaches only connections with an open gate for it.
    pub fn gate_event(&self, event: &str) {
        if let Ok(mut gated) = self.gated.lock() {
            gated.entry(event.to_string()).or_default();
        }
    }

    /// Opens (`Some`) or closes (`None`) the gate `key` of `connection` for the gated `event`.
    pub fn set_gate(&self, event: &str, connection: u64, key: &str, gate: Option<Gate>) {
        let Ok(mut gated) = self.gated.lock() else {
            return;
        };
        let gates = gated.entry(event.to_string()).or_default();
        let of_connection = gates.entry(connection).or_default();
        match gate {
            Some(gate) => {
                of_connection.insert(key.to_string(), gate);
            }
            None => {
                of_connection.remove(key);
            }
        }
        if of_connection.is_empty() {
            gates.remove(&connection);
        }
    }

    /// Whether any connection holds an open gate `key` of `event`.
    pub fn gate_open(&self, event: &str, key: &str) -> bool {
        self.gated.lock().is_ok_and(|gated| {
            gated
                .get(event)
                .is_some_and(|gates| gates.values().any(|keys| keys.contains_key(key)))
        })
    }

    /// Whether `connection` may get `event` with `params`: always for an ungated event, through a gate otherwise.
    fn passes(&self, event: &str, connection: u64, params: &serde_json::Value) -> bool {
        let Ok(gated) = self.gated.lock() else {
            return false;
        };
        match gated.get(event) {
            None => true,
            Some(gates) => gates
                .get(&connection)
                .is_some_and(|keys| keys.values().any(|gate| gate(params))),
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
        let wanted = subscribers.iter().filter(|(connection, s)| {
            wants(&s.filters, name) && self.passes(name, **connection, &message.params)
        });
        for (_, subscriber) in wanted {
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
