//! The place of a way's circuit: everybody who needs one waits for the same.

use std::sync::Arc;

use tokio::sync::watch;

use crate::network::Circuit;

/// What is in the place.
#[derive(Debug, Clone, Default)]
enum Held {
    /// Nothing yet.
    #[default]
    Nothing,
    /// A circuit is being built.
    Coming,
    /// A circuit.
    Circuit(Arc<dyn Circuit>),
    /// The last one could not be built.
    Lacking(Arc<str>),
}

/// The place.
#[derive(Debug, Default)]
pub(crate) struct Slot(watch::Sender<Held>);

impl Slot {
    /// The circuit that is there and lives.
    pub(crate) fn living(&self) -> Option<Arc<dyn Circuit>> {
        match &*self.0.borrow() {
            Held::Circuit(circuit) if !circuit.has_ended() => Some(circuit.clone()),
            _ => None,
        }
    }

    /// Whether the caller has to bring a circuit: there is none, and nobody else is about to.
    pub(crate) fn claim(&self) -> bool {
        self.0.send_if_modified(|held| {
            let wanted = match held {
                Held::Coming => false,
                Held::Circuit(circuit) => circuit.has_ended(),
                Held::Nothing | Held::Lacking(_) => true,
            };
            if wanted {
                *held = Held::Coming;
            }
            wanted
        })
    }

    /// Puts a circuit in, or why there is none; ends the one that was there.
    pub(crate) fn put(&self, brought: Result<Arc<dyn Circuit>, String>) {
        let held = match brought {
            Ok(circuit) => Held::Circuit(circuit),
            Err(why) => Held::Lacking(why.into()),
        };
        if let Held::Circuit(before) = self.0.send_replace(held) {
            before.end();
        }
    }

    /// The circuit once it is there.
    pub(crate) async fn arrived(&self) -> Result<Arc<dyn Circuit>, Arc<str>> {
        let mut held = self.0.subscribe();
        loop {
            match &*held.borrow_and_update() {
                Held::Circuit(circuit) => return Ok(circuit.clone()),
                Held::Lacking(why) => return Err(why.clone()),
                Held::Nothing | Held::Coming => {}
            }
            if held.changed().await.is_err() {
                return Err("the way has ended".into());
            }
        }
    }
}

impl Drop for Slot {
    fn drop(&mut self) {
        if let Held::Circuit(circuit) = &*self.0.borrow() {
            circuit.end();
        }
    }
}
