//! What a connection keeps going in an engine until it says otherwise: frame deliveries and request logs. They cost
//! the engine work, so they end with the connection, however it ends.

use std::collections::{HashMap, HashSet};
use std::sync::{Mutex, MutexGuard, PoisonError};

use lb_api::methods::frames::open::FramesId;

/// One thing a connection keeps going, of the profile with this id.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) enum Holding {
    /// A frame delivery.
    Frames { profile: String, frames: FramesId },
    /// The request log.
    RequestLog { profile: String },
}

/// The holdings of every connection.
#[derive(Debug, Default)]
pub(crate) struct Holdings {
    held: Mutex<HashMap<u64, HashSet<Holding>>>,
}

impl Holdings {
    pub(crate) fn add(&self, connection: u64, holding: Holding) {
        self.lock().entry(connection).or_default().insert(holding);
    }

    /// Forgets `holding`, whichever connection has it: one may end what another began.
    pub(crate) fn remove(&self, holding: &Holding) {
        self.lock().retain(|_, held| {
            held.remove(holding);
            !held.is_empty()
        });
    }

    /// Everything `connection` held; it holds nothing afterwards.
    pub(crate) fn take(&self, connection: u64) -> HashSet<Holding> {
        self.lock().remove(&connection).unwrap_or_default()
    }

    fn lock(&self) -> MutexGuard<'_, HashMap<u64, HashSet<Holding>>> {
        self.held.lock().unwrap_or_else(PoisonError::into_inner)
    }
}
