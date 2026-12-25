//! What becomes of a route's open sessions when its proxy goes on from another exit address. At home a router that gets
//! another address leaves no connection on the old one; behind a proxy open sessions stay on the old exit while new ones
//! leave from the new one, and a site sees one visit from two addresses. So a connection ends as soon as it pauses (what
//! is being loaded comes to its end), one of QUIC too: its server would go on counting it to the old address. WebRTC's
//! association goes on through the proxy's next one (`crate::associate`), as behind a router with another address.

use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use lb_udp_relay::Meter;

use crate::accounting::Traffic;
use crate::kill_switch::Cut;

/// A connection that carried nothing for this long has paused.
const PAUSE: Duration = Duration::from_secs(2);

/// Counts what one connection carries.
#[derive(Debug, Default)]
pub struct Pulse(AtomicU64);

impl Pulse {
    /// Something went through.
    pub(crate) fn beat(&self) {
        self.0.fetch_add(1, Ordering::Relaxed);
    }

    fn count(&self) -> u64 {
        self.0.load(Ordering::Relaxed)
    }
}

/// The counters of a route with the pulse of one association.
pub(crate) struct Beating<'a> {
    pub(crate) traffic: &'a Traffic,
    pub(crate) pulse: &'a Pulse,
}

impl Meter for Beating<'_> {
    fn sent(&self, bytes: u64) {
        self.traffic.sent(bytes);
        self.pulse.beat();
    }

    fn received(&self, bytes: u64) {
        self.traffic.received(bytes);
        self.pulse.beat();
    }
}

/// Resolves when the exit has moved and the connection has paused since.
pub(crate) async fn left_behind(moves: &mut Cut, pulse: &Pulse) {
    moves.cut().await;
    paused(pulse).await;
}

/// Resolves when the connection has paused.
pub(crate) async fn paused(pulse: &Pulse) {
    loop {
        let before = pulse.count();
        tokio::time::sleep(PAUSE).await;
        if pulse.count() == before {
            return;
        }
    }
}
