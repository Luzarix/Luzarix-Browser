//! Routes: a token (the SOCKS5 user name an engine logs in with) → the profile's way out. Tokens are 32 random
//! bytes, made by the gateway for each run; other programs on the computer cannot guess one (conflict row 11).

use std::borrow::Borrow;
use std::collections::HashMap;
use std::fmt;
use std::sync::{Arc, PoisonError, RwLock};

use lb_upstream::Upstream;

use crate::accounting::Traffic;
use crate::kill_switch::KillSwitch;
use crate::names::Names;
use crate::resolver::Resolver;

/// Where a route's traffic goes.
#[derive(Debug, Clone)]
pub enum Way {
    /// Through this upstream: a proxy, or the direct connector for a profile without a proxy.
    Upstream(Arc<dyn Upstream>),
    /// Nowhere: every session is refused (the proxy is missing or down). Never a direct connection.
    Blocked(String),
}

/// A route token.
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct Token(String);

impl Token {
    /// A random token: 32 bytes as 64 hex digits (fits a SOCKS5 user name).
    pub fn generate() -> Token {
        let mut bytes = [0u8; 32];
        getrandom::fill(&mut bytes).expect("the system's random source");
        Token(bytes.iter().map(|b| format!("{b:02x}")).collect())
    }

    /// The token as the engine sends it.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for Token {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Token(..)")
    }
}

impl Borrow<str> for Token {
    fn borrow(&self) -> &str {
        &self.0
    }
}

/// One profile's route.
#[derive(Debug)]
pub struct Route {
    /// A name for diagnostics (the profile id).
    pub label: String,
    way: RwLock<Way>,
    /// The switch that ends the route's sessions.
    pub switch: KillSwitch,
    /// Told when the way stays and leaves from another address (`crate::exit_move`).
    pub(crate) moves: KillSwitch,
    /// The route's counters.
    pub traffic: Traffic,
    /// The names asked for through it.
    pub(crate) names: Names,
}

impl Route {
    /// The way now.
    pub fn way(&self) -> Way {
        self.way
            .read()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }
}

/// The routes of a gateway.
#[derive(Debug, Default)]
pub struct Routes {
    table: RwLock<HashMap<Token, Arc<Route>>>,
    resolver: Arc<Resolver>,
}

impl Routes {
    /// No routes yet; `resolver` answers the names of each.
    pub(crate) fn answered_by(resolver: Resolver) -> Routes {
        Routes {
            table: RwLock::default(),
            resolver: Arc::new(resolver),
        }
    }

    /// Adds a route; returns its token.
    pub fn add(&self, label: impl Into<String>, way: Way) -> Token {
        let token = Token::generate();
        let route = Route {
            label: label.into(),
            way: RwLock::new(way),
            switch: KillSwitch::default(),
            moves: KillSwitch::default(),
            traffic: Traffic::default(),
            names: Names::of(self.resolver.clone()),
        };
        self.table
            .write()
            .unwrap_or_else(PoisonError::into_inner)
            .insert(token.clone(), Arc::new(route));
        token
    }

    /// The route of a token.
    pub fn get(&self, token: &str) -> Option<Arc<Route>> {
        self.table
            .read()
            .unwrap_or_else(PoisonError::into_inner)
            .get(token)
            .cloned()
    }

    /// Gives a route another way and ends its open sessions; `false` when there is no such route.
    pub fn replace(&self, token: &Token, way: Way) -> bool {
        let Some(route) = self.get(token.as_str()) else {
            return false;
        };
        *route.way.write().unwrap_or_else(PoisonError::into_inner) = way;
        route.switch.cut();
        true
    }

    /// The proxy of a route goes on from another exit address: its open sessions leave the old one; `false` when there
    /// is no such route.
    pub fn exit_moved(&self, token: &Token) -> bool {
        let route = self.get(token.as_str());
        route.is_some_and(|route| {
            route.moves.cut();
            true
        })
    }

    /// Removes a route and ends its open sessions.
    pub fn remove(&self, token: &Token) -> Option<Arc<Route>> {
        let route = self
            .table
            .write()
            .unwrap_or_else(PoisonError::into_inner)
            .remove(token.as_str())?;
        route.switch.cut();
        Some(route)
    }

    /// The number of routes.
    pub fn len(&self) -> usize {
        self.table
            .read()
            .unwrap_or_else(PoisonError::into_inner)
            .len()
    }

    /// Whether there are no routes.
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}
