//! What becomes of a route's open sessions when its proxy goes on from another exit address. At home a router that gets
//! another address leaves no connection on the old one; behind a proxy open sessions stay on the old exit while new ones
//! leave from the new one, and a site sees one visit from two addresses. So a connection ends as soon as it pauses (what
//! is being loaded comes to its end), one of QUIC too: its server would go on counting it to the old address. WebRTC's
//! association goes on through the proxy's next one (`crate::associate`), as behind a router with another address.

use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

use lb_udp_relay::Meter;

use crate::accounting::Traffic;
use crate::kill_switch::Cut;

/// A connection that carried nothing for this long has paused.
const PAUSE: Duration = Duration::from_secs(2);

/// When one connection last carried something.
#[derive(Debug)]
pub struct Pulse {
    began: Instant,
    /// Milliseconds after `began`.
    last: AtomicU64,
}

impl Default for Pulse {
    fn default() -> Self {
        Pulse {
            began: Instant::now(),
            last: AtomicU64::new(0),
        }
    }
}

impl Pulse {
    /// Something went through.
    pub(crate) fn beat(&self) {
        let now = u64::try_from(self.began.elapsed().as_millis()).unwrap_or(u64::MAX);
        self.last.store(now, Ordering::Relaxed);
    }

    /// How long nothing went through.
    fn quiet(&self) -> Duration {
        let last = Duration::from_millis(self.last.load(Ordering::Relaxed));
        self.began.elapsed().saturating_sub(last)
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

/// Resolves when the connection has paused; at once when it is quiet already.
pub(crate) async fn paused(pulse: &Pulse) {
    while let Some(left) = PAUSE.checked_sub(pulse.quiet())
        && !left.is_zero()
    {
        tokio::time::sleep(left).await;
    }
}
