//! A profile's way through Tor: one circuit for all its connections while the circuit lives, then another one in the
//! same country. It has no other way: without a circuit nothing is opened.

use std::fmt;
use std::io;
use std::sync::{Arc, Mutex, PoisonError};

use lb_profile_schema::locale::CountryCode;
use lb_socks::{Address, Destination};
use lb_upstream::{Associating, Connecting, Upstream, UpstreamError, UpstreamResult};
use tokio::sync::watch;

use crate::client::Use;
use crate::network::{Circuit, NoCircuit, Trouble};
use crate::slot::Slot;

/// How many circuits are tried for an exit other than the present one.
const TRIES: u32 = 6;

/// Where the exit has to be.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum Place {
    /// Anywhere.
    #[default]
    Anywhere,
    /// In this country as long as Tor has an exit there: the profile's clock and languages are those of the country.
    Rather(CountryCode),
    /// In this country and in no other.
    Only(CountryCode),
}

/// The way.
pub struct TorWay {
    inner: Arc<Inner>,
}

struct Inner {
    used: Use,
    place: Mutex<Place>,
    slot: Slot,
    /// Circuits that came without being asked for as another exit.
    openings: watch::Sender<u64>,
    /// Held while another exit is looked for.
    changing: tokio::sync::Mutex<()>,
}

impl fmt::Debug for TorWay {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("TorWay")
            .field("place", &self.inner.place())
            .finish_non_exhaustive()
    }
}

impl TorWay {
    pub(crate) fn through(used: Use, place: Place) -> TorWay {
        TorWay {
            inner: Arc::new(Inner {
                used,
                place: Mutex::new(place),
                slot: Slot::default(),
                openings: watch::Sender::default(),
                changing: tokio::sync::Mutex::default(),
            }),
        }
    }

    /// Resolves when the program is connected to Tor; an error when that was given up.
    pub async fn connected(&self) -> Result<(), Trouble> {
        self.inner.used.ready().await
    }

    /// Resolves when there is a circuit; an error says why there is none.
    pub async fn opened(&self) -> Result<(), String> {
        let circuit = self.circuit().await;
        circuit.map(|_| ()).map_err(|why| why.to_string())
    }

    /// From now on another circuit has its exit in `place`; the present one stays.
    pub fn keep_to(&self, place: Place) {
        *self
            .inner
            .place
            .lock()
            .unwrap_or_else(PoisonError::into_inner) = place;
    }

    /// Counts the circuits that came by themselves: every one after the first shows sites another address, most likely.
    /// Those of [`TorWay::change_exit`] do not count, its caller knows.
    pub fn openings(&self) -> watch::Receiver<u64> {
        self.inner.openings.subscribe()
    }

    /// Goes on from another exit in the same place; everything open ends then. An error leaves the way as it is.
    pub async fn change_exit(&self) -> Result<(), String> {
        let _turn = self.inner.changing.lock().await;
        let before = self.circuit().await.ok();
        for _ in 0..TRIES {
            let circuit = self.inner.find().await?;
            if before.as_ref().map(|before| before.exit()) != Some(circuit.exit()) {
                self.inner.slot.put(Ok(circuit));
                return Ok(());
            }
            circuit.end();
        }
        Err("Tor has no other exit there now".into())
    }

    /// The circuit of now, or the next one.
    async fn circuit(&self) -> Result<Arc<dyn Circuit>, Arc<str>> {
        if let Some(circuit) = self.inner.slot.living() {
            return Ok(circuit);
        }
        if self.inner.slot.claim() {
            // On its own: whoever waits for it may give up, the next one finds it then.
            let inner = self.inner.clone();
            tokio::spawn(async move { inner.put(inner.find().await) });
        }
        self.inner.slot.arrived().await
    }

    async fn stream(&self, target: &Destination) -> UpstreamResult<lb_upstream::Tunnel> {
        let circuit = self.circuit().await;
        let circuit =
            circuit.map_err(|why| UpstreamError::Unreachable(io::Error::other(why.to_string())))?;
        circuit.connect(target).await
    }
}

impl Inner {
    fn place(&self) -> Place {
        self.place
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }

    fn put(&self, brought: Result<Arc<dyn Circuit>, String>) {
        let opened = brought.is_ok();
        self.slot.put(brought);
        if opened {
            self.openings.send_modify(|count| *count += 1);
        }
    }

    /// A circuit with its exit where it has to be.
    async fn find(&self) -> Result<Arc<dyn Circuit>, String> {
        self.used.ready().await.map_err(|e| e.to_string())?;
        let network = self.used.client().network();
        let found = match self.place() {
            Place::Anywhere => network.circuit(None).await,
            Place::Only(country) => network.circuit(Some(&country)).await,
            Place::Rather(country) => match network.circuit(Some(&country)).await {
                Err(NoCircuit::NoExit(_)) => network.circuit(None).await,
                found => found,
            },
        };
        found.map_err(|e| e.to_string())
    }
}

fn is_onion(address: &Address) -> bool {
    let Address::Domain(name) = address else {
        return false;
    };
    let name = name.strip_suffix('.').unwrap_or(name);
    let top = name.rsplit('.').next().unwrap_or(name);
    top.eq_ignore_ascii_case("onion")
}

impl Upstream for TorWay {
    fn connect<'a>(&'a self, target: &'a Destination) -> Connecting<'a> {
        if matches!(target.address, Address::V6(_)) {
            // At once, as a computer without IPv6 knows it: hardly any exit has it.
            return Box::pin(async {
                let no_ipv6 = io::ErrorKind::NetworkUnreachable.into();
                Err(UpstreamError::Unreachable(no_ipv6))
            });
        }
        if is_onion(&target.address) {
            // As in every Chrome: such a name leads nowhere (RFC 7686), and a page must not learn of Tor by it.
            return Box::pin(async { Err(UpstreamError::Resolve("no such name".into())) });
        }
        Box::pin(self.stream(target))
    }

    fn associate(&self) -> Associating<'_> {
        Box::pin(async { Err(UpstreamError::UdpUnsupported) })
    }

    fn carries_udp(&self) -> bool {
        false
    }

    fn carries_ipv6(&self) -> bool {
        false
    }
}
