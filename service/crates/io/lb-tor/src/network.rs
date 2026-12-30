//! What this crate asks of a client of the Tor network, so that tests can bring a network of their own.

use std::fmt;
use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;

use lb_api::methods::tor::countries::TorCountryList;
use lb_api::methods::tor::status::TorProblem;
use lb_profile_schema::locale::CountryCode;
use lb_socks::Destination;
use lb_upstream::Connecting;
use tokio::sync::watch;

/// Something that takes a while.
pub type Doing<'a, T> = Pin<Box<dyn Future<Output = T> + Send + 'a>>;

/// How far a client is.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Progress {
    /// Part of the way to `ready`, 0 to 100.
    pub percent: u8,
    /// Circuits can be built.
    pub ready: bool,
    /// What holds it up.
    pub trouble: Option<Trouble>,
}

/// Why there is no connection to the network.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Trouble {
    /// The kind.
    pub problem: TorProblem,
    /// The client's own words, in English.
    pub detail: String,
}

impl fmt::Display for Trouble {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let known = match self.problem {
            TorProblem::Offline => "this computer has no connection to the internet",
            TorProblem::Blocked => "this network does not let connections to Tor through",
            TorProblem::Clock => "the clock of this computer is wrong",
            TorProblem::Other => return write!(f, "no connection to Tor: {}", self.detail),
        };
        write!(f, "no connection to Tor: {known} ({})", self.detail)
    }
}

/// Why there is no circuit.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NoCircuit {
    /// No relay in the country lets web pages through.
    NoExit(CountryCode),
    /// None could be built.
    Failed(String),
}

impl fmt::Display for NoCircuit {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoExit(country) => write!(f, "Tor has no exit in {} now", country.0),
            Self::Failed(why) => write!(f, "no way through Tor was found: {why}"),
        }
    }
}

/// A client of the Tor network.
pub trait Network: Send + Sync + fmt::Debug {
    /// Connects, or wakes a client that rests; resolves when it is ready or gave up. [`Network::progress`] tells what
    /// happens meanwhile.
    fn connect(&self) -> Doing<'_, Result<(), Trouble>>;

    /// How far it is, also after it was ready.
    fn progress(&self) -> watch::Receiver<Progress>;

    /// Nobody needs it now: it fetches and builds nothing until the next [`Network::connect`].
    fn rest(&self);

    /// A circuit that nobody else uses or gets, with its exit in `country` when one is given.
    fn circuit<'a>(
        &'a self,
        country: Option<&'a CountryCode>,
    ) -> Doing<'a, Result<Arc<dyn Circuit>, NoCircuit>>;

    /// The countries with exits, as this client or an earlier one learnt them.
    fn countries(&self) -> Option<TorCountryList>;
}

/// A circuit: three relays, the last of which opens the connections. It ends when it is dropped.
pub trait Circuit: Send + Sync + fmt::Debug {
    /// Which relay the exit is; two circuits with the same one show the same address.
    fn exit(&self) -> &str;

    /// A TCP stream to `target` from the exit.
    fn connect<'a>(&'a self, target: &'a Destination) -> Connecting<'a>;

    /// Whether it has ended.
    fn has_ended(&self) -> bool;

    /// Ends it and every stream in it.
    fn end(&self);
}
