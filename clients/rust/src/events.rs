//! The events of a session, in the order the service sent them.

use lb_rpc::Event as EventPayload;
use serde_json::Value;
use tokio::sync::mpsc::Receiver;

/// One event as it came.
#[derive(Debug, Clone, PartialEq)]
pub struct Event {
    /// Wire name (`profile.state`).
    pub name: String,
    /// Its payload.
    pub params: Value,
}

impl Event {
    /// The payload as `E`, when the event is an `E`.
    pub fn decode<E: EventPayload>(&self) -> Option<E> {
        (self.name == E::NAME)
            .then(|| serde_json::from_value(self.params.clone()).ok())
            .flatten()
    }
}

/// The events a connection asked for. Up to 4096 wait to be read; later ones are dropped, so keep reading.
#[derive(Debug)]
pub struct Events {
    queue: Receiver<(String, Value)>,
}

impl Events {
    pub(crate) fn new(queue: Receiver<(String, Value)>) -> Events {
        Events { queue }
    }

    /// The next event; `None` once the connection is closed.
    pub async fn next(&mut self) -> Option<Event> {
        let (name, params) = self.queue.recv().await?;
        Some(Event { name, params })
    }

    /// The next `E` that `matches`, passing over every other event; `None` once the connection is closed. Put a time
    /// limit around it where the event may never come.
    pub async fn wait<E: EventPayload>(&mut self, matches: impl Fn(&E) -> bool) -> Option<E> {
        loop {
            let event = self.next().await?;
            if let Some(payload) = event.decode::<E>().filter(|payload| matches(payload)) {
                return Some(payload);
            }
        }
    }
}
