//! A Tor network in memory for `lb_tor`: exits in countries, circuits that are counted and can be broken, a connection
//! that waits, comes or is given up. Every connection is recorded with the number of its circuit.

use std::fmt;
use std::io;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, PoisonError};

use lb_api::methods::tor::countries::{TorCountry, TorCountryList};
use lb_profile_schema::Timestamp;
use lb_profile_schema::locale::CountryCode;
use lb_socks::{Address, Destination};
use lb_tor::network::{Circuit, Doing, Network, NoCircuit, Progress, Trouble};
use lb_upstream::{Connecting, FixedNames, Tunnel, UpstreamError, UpstreamResult};
use tokio::sync::watch;

use crate::Seen;
use crate::ip_echo::answer;
use crate::serve::{connect_target, pipe};

/// The host name under which an exit tells its own address over plain HTTP. Nothing outside this network knows it.
pub const IP_SERVICE: &str = "ip.tor.test";

/// An exit.
#[derive(Debug, Clone)]
pub struct Exit {
    /// Its country, as Tor says.
    pub country: &'static str,
    /// Its address.
    pub address: &'static str,
}

/// Whether the network lets a client in.
#[derive(Debug, Clone, Default)]
pub enum Gate {
    /// The connection does not get any further.
    #[default]
    Closed,
    /// Connected.
    Open,
    /// The client gives up.
    Refuses(Trouble),
}

/// The network.
#[derive(Debug)]
pub struct FakeTor {
    exits: Vec<Exit>,
    names: Arc<FixedNames>,
    gate: watch::Sender<Gate>,
    progress: watch::Sender<Progress>,
    circuits: Mutex<Vec<Arc<watch::Sender<bool>>>>,
    /// `<circuit> <exit> <host>:<port>` of every connection.
    pub seen: Seen,
    /// How often the client was let rest.
    pub rests: AtomicUsize,
}

impl FakeTor {
    /// A network with `exits`, whose relays resolve names with `names`.
    pub fn with(exits: &[Exit], names: Arc<FixedNames>, gate: Gate) -> Arc<FakeTor> {
        Arc::new(FakeTor {
            exits: exits.to_vec(),
            names,
            gate: watch::Sender::new(gate),
            progress: watch::Sender::default(),
            circuits: Mutex::default(),
            seen: Seen::default(),
            rests: AtomicUsize::new(0),
        })
    }

    /// Opens or closes the way in.
    pub fn set(&self, gate: Gate) {
        self.gate.send_replace(gate);
    }

    /// The client got as far as `percent`.
    pub fn reaches(&self, percent: u8) {
        self.progress
            .send_modify(|progress| progress.percent = percent);
    }

    /// Every circuit there is breaks.
    pub fn breaks(&self) {
        for circuit in self
            .circuits
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .iter()
        {
            circuit.send_replace(true);
        }
    }

    /// How many circuits were built.
    pub fn built(&self) -> usize {
        self.circuits
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .len()
    }

    async fn let_in(&self) -> Result<(), Trouble> {
        let mut gate = self.gate.subscribe();
        loop {
            match gate.borrow_and_update().clone() {
                Gate::Open => return Ok(()),
                Gate::Refuses(trouble) => return Err(trouble),
                Gate::Closed => {}
            }
            // The network holds the sender: it is there as long as it is asked.
            let _ = gate.changed().await;
        }
    }

    fn next(&self, country: Option<&CountryCode>) -> Result<Arc<dyn Circuit>, NoCircuit> {
        let there = |exit: &&Exit| country.is_none_or(|country| country.0 == exit.country);
        let fitting: Vec<&Exit> = self.exits.iter().filter(there).collect();
        let mut circuits = self.circuits.lock().unwrap_or_else(PoisonError::into_inner);
        let exit = match (fitting.get(circuits.len() % fitting.len().max(1)), country) {
            (Some(exit), _) => (*exit).clone(),
            (None, Some(country)) => return Err(NoCircuit::NoExit(country.clone())),
            (None, None) => return Err(NoCircuit::Failed("no exits".into())),
        };
        let ended = Arc::new(watch::Sender::new(false));
        circuits.push(ended.clone());
        Ok(Arc::new(FakeCircuit {
            number: circuits.len(),
            exit,
            names: self.names.clone(),
            seen: self.seen.clone(),
            ended,
        }))
    }
}

impl Network for FakeTor {
    fn connect(&self) -> Doing<'_, Result<(), Trouble>> {
        Box::pin(self.let_in())
    }

    fn progress(&self) -> watch::Receiver<Progress> {
        self.progress.subscribe()
    }

    fn rest(&self) {
        self.rests.fetch_add(1, Ordering::Relaxed);
    }

    fn circuit<'a>(
        &'a self,
        country: Option<&'a CountryCode>,
    ) -> Doing<'a, Result<Arc<dyn Circuit>, NoCircuit>> {
        Box::pin(async move { self.next(country) })
    }

    fn countries(&self) -> Option<TorCountryList> {
        let mut countries: Vec<TorCountry> = Vec::new();
        for exit in &self.exits {
            let country = CountryCode(exit.country.into());
            match countries.iter_mut().find(|known| known.country == country) {
                Some(known) => known.exits += 1,
                None => countries.push(TorCountry { country, exits: 1 }),
            }
        }
        let as_of = serde_json::from_value::<Timestamp>("2026-12-29T12:00:00Z".into()).ok()?;
        Some(TorCountryList { as_of, countries })
    }
}

struct FakeCircuit {
    number: usize,
    exit: Exit,
    names: Arc<FixedNames>,
    seen: Seen,
    ended: Arc<watch::Sender<bool>>,
}

impl fmt::Debug for FakeCircuit {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "circuit {} to {}", self.number, self.exit.address)
    }
}

impl FakeCircuit {
    async fn stream(&self, target: &Destination) -> UpstreamResult<Tunnel> {
        let host = match &target.address {
            Address::V4(ip) => ip.to_string(),
            Address::V6(ip) => ip.to_string(),
            Address::Domain(name) => name.clone(),
        };
        let (exit, port) = (self.exit.address, target.port);
        self.seen
            .push(format!("{} {exit} {host}:{port}", self.number));
        if *self.ended.borrow() {
            return Err(UpstreamError::Unreached("the circuit has ended".into()));
        }
        let (near, mut far) = tokio::io::duplex(1 << 16);
        let mut ended = self.ended.subscribe();
        if host == IP_SERVICE {
            tokio::spawn(async move { answer(&mut far, exit).await });
            return Ok(Box::new(near));
        }
        let site = connect_target(&self.names, &host, port).await;
        let site = site.map_err(|e: io::Error| UpstreamError::Refused(e.to_string()))?;
        tokio::spawn(async move {
            tokio::select! {
                () = pipe(far, site) => {}
                _ = ended.wait_for(|ended| *ended) => {}
            }
        });
        Ok(Box::new(near))
    }
}

impl Circuit for FakeCircuit {
    fn exit(&self) -> &str {
        self.exit.address
    }

    fn connect<'a>(&'a self, target: &'a Destination) -> Connecting<'a> {
        Box::pin(self.stream(target))
    }

    fn has_ended(&self) -> bool {
        *self.ended.borrow()
    }

    fn end(&self) {
        self.ended.send_replace(true);
    }
}
