//! Who may take a place at the network listener: limits on clients, on connections that have not shown the token yet
//! (in all and per address), and a pause for an address that keeps presenting a wrong token.

use std::collections::HashMap;
use std::net::{IpAddr, Ipv6Addr};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

/// Connected clients at most.
pub const MAX_CLIENTS: usize = 64;
/// Connections without `session.hello` at most, of one address and in all.
pub const MAX_WAITING_PER_ADDRESS: usize = 8;
/// See [`MAX_WAITING_PER_ADDRESS`].
pub const MAX_WAITING: usize = 32;
/// Wrong tokens of one address within [`PAUSE`] before it is not heard any more.
pub const MAX_FAILURES: u32 = 10;
/// How long failures count: an address over the limit is heard again this long after its first one.
pub const PAUSE: Duration = Duration::from_secs(600);
/// Addresses whose failures are remembered.
const MAX_REMEMBERED: usize = 1024;

#[derive(Debug, Default)]
struct State {
    clients: usize,
    waiting: HashMap<IpAddr, usize>,
    /// Failures of an address, and when the first of them was.
    failures: HashMap<IpAddr, (u32, Instant)>,
}

/// The places at one listener.
#[derive(Debug, Default)]
pub(crate) struct Admission(Mutex<State>);

impl Admission {
    fn state(&self) -> MutexGuard<'_, State> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// A place for a new connection from `peer`; `None` when there is none for it.
    pub(crate) fn enter(self: &Arc<Self>, peer: IpAddr) -> Option<Waiting> {
        let peer = network_of(peer);
        let mut state = self.state();
        state
            .failures
            .retain(|_, (_, first)| first.elapsed() < PAUSE);
        let failed = state.failures.get(&peer).map_or(0, |(count, _)| *count);
        let waiting: usize = state.waiting.values().sum();
        let own = state.waiting.get(&peer).copied().unwrap_or_default();
        if failed >= MAX_FAILURES
            || waiting >= MAX_WAITING
            || own >= MAX_WAITING_PER_ADDRESS
            || state.clients + waiting >= MAX_CLIENTS
        {
            return None;
        }
        state.waiting.insert(peer, own + 1);
        Some(Waiting {
            places: self.clone(),
            peer,
        })
    }

    /// Notes a wrong token from `peer`.
    fn failed(&self, peer: IpAddr) {
        let mut state = self.state();
        if state.failures.len() >= MAX_REMEMBERED
            && let Some(oldest) = oldest(&state.failures)
        {
            state.failures.remove(&oldest);
        }
        let entry = state.failures.entry(peer);
        entry.or_insert_with(|| (0, Instant::now())).0 += 1;
    }

    /// Connected clients.
    pub(crate) fn clients(&self) -> usize {
        self.state().clients
    }
}

fn oldest(failures: &HashMap<IpAddr, (u32, Instant)>) -> Option<IpAddr> {
    let first = failures.iter().min_by_key(|(_, (_, first))| *first)?;
    Some(*first.0)
}

/// What counts as one address: an IPv6 network of 64 bits belongs to one customer.
fn network_of(peer: IpAddr) -> IpAddr {
    match peer.to_canonical() {
        IpAddr::V6(address) => {
            let [a, b, c, d, ..] = address.segments();
            IpAddr::V6(Ipv6Addr::new(a, b, c, d, 0, 0, 0, 0))
        }
        v4 => v4,
    }
}

/// A place among the connections that have not shown the token yet, until dropped or [`Waiting::admit`]ted.
#[derive(Debug)]
pub(crate) struct Waiting {
    places: Arc<Admission>,
    peer: IpAddr,
}

impl Waiting {
    /// The client did not show the token.
    pub(crate) fn failed(&self) {
        self.places.failed(self.peer);
    }

    /// The client showed the token: it takes a client's place, and its address starts afresh.
    pub(crate) fn admit(self) -> Admitted {
        let mut state = self.places.state();
        state.clients += 1;
        state.failures.remove(&self.peer);
        drop(state);
        Admitted(self.places.clone())
    }
}

impl Drop for Waiting {
    fn drop(&mut self) {
        let mut state = self.places.state();
        if let Some(own) = state.waiting.get_mut(&self.peer) {
            *own -= 1;
            if *own == 0 {
                state.waiting.remove(&self.peer);
            }
        }
    }
}

/// A connected client's place, until dropped.
#[derive(Debug)]
pub(crate) struct Admitted(Arc<Admission>);

impl Drop for Admitted {
    fn drop(&mut self) {
        self.0.state().clients -= 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn address(text: &str) -> IpAddr {
        text.parse().expect("address")
    }

    #[test]
    fn an_address_takes_no_more_than_its_places() {
        let places = Arc::new(Admission::default());
        let one = address("192.0.2.1");
        let mut held: Vec<_> = (0..MAX_WAITING_PER_ADDRESS)
            .map(|_| places.enter(one).expect("a place"))
            .collect();
        assert!(places.enter(one).is_none());
        let other = places.enter(address("192.0.2.2")).expect("another's place");
        held.pop();
        assert!(places.enter(one).is_some());
        let client = other.admit();
        assert_eq!(places.clients(), 1);
        drop(client);
        assert_eq!(places.clients(), 0);
    }

    #[test]
    fn wrong_tokens_silence_an_address_until_a_right_one() {
        let places = Arc::new(Admission::default());
        let one = address("2001:db8:1:2::1");
        let waiting = places.enter(one).expect("a place");
        for _ in 0..MAX_FAILURES {
            waiting.failed();
        }
        assert!(places.enter(address("2001:db8:1:2::ffff")).is_none());
        assert!(places.enter(address("2001:db8:1:3::1")).is_some());
        let _client = waiting.admit();
        assert!(places.enter(one).is_some());
    }

    #[test]
    fn the_memory_for_failures_is_bounded() {
        let places = Arc::new(Admission::default());
        for n in 0..=(MAX_REMEMBERED as u32 + 10) {
            places.failed(IpAddr::V4(n.into()));
        }
        assert_eq!(places.state().failures.len(), MAX_REMEMBERED);
    }
}
