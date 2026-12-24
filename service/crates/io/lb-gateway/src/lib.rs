//! The gateway: the one way profile traffic leaves the computer. The engine speaks SOCKS5 to a listener on
//! `127.0.0.1` ([`listener`]); the SOCKS5 user name is a route token ([`route`]) that names the profile's way out —
//! a proxy or the direct connector of `lb-upstream`. A session ([`session`]) with no route, a blocked route or a
//! failing upstream is refused; nothing ever falls back to a direct connection. Changing or ending a route cuts its
//! open sessions ([`kill_switch`]); bytes are counted per route ([`accounting`]) within [`limits`]. UDP ASSOCIATE is
//! relayed through the upstream's own association (`lb-udp-relay`); an upstream without UDP refuses it.

#![forbid(unsafe_code)]

pub mod accounting;
mod associate;
pub mod codes;
pub mod dns;
mod dns_ports;
pub mod kill_switch;
pub mod limits;
pub mod listener;
pub mod resolver;
pub mod route;
pub mod session;

use std::io;
use std::sync::Arc;

use tokio::sync::Semaphore;

pub use accounting::{Traffic, TrafficSnapshot};
pub use dns::DnsEndpoint;
pub use limits::Limits;
pub use listener::Listener;
pub use resolver::Resolver;
pub use route::{Route, Routes, Token, Way};

/// What every listener of a gateway shares.
#[derive(Debug)]
pub(crate) struct Shared {
    pub(crate) routes: Routes,
    pub(crate) limits: Limits,
    pub(crate) resolver: Arc<Resolver>,
    pub(crate) sessions: Arc<Semaphore>,
}

/// The gateway of a service.
#[derive(Debug, Clone)]
pub struct Gateway {
    shared: Arc<Shared>,
}

impl Gateway {
    /// A gateway without routes or listeners.
    pub fn new(limits: Limits) -> Gateway {
        Gateway::with_resolver(limits, Resolver::default())
    }

    /// The same with another resolver behind the routes' DNS endpoints.
    pub fn with_resolver(limits: Limits, resolver: Resolver) -> Gateway {
        Gateway {
            shared: Arc::new(Shared {
                routes: Routes::default(),
                sessions: Arc::new(Semaphore::new(limits.sessions)),
                limits,
                resolver: Arc::new(resolver),
            }),
        }
    }

    /// The routes.
    pub fn routes(&self) -> &Routes {
        &self.shared.routes
    }

    /// The limits.
    pub fn limits(&self) -> &Limits {
        &self.shared.limits
    }

    /// A listener on `127.0.0.1` with a random port (one per engine host).
    pub async fn listen(&self) -> io::Result<Listener> {
        listener::open(self.shared.clone()).await
    }

    /// The DNS endpoint of the route `token` (ADR 0006): Chrome's DNS client asks it; queries go through the
    /// route's way out. `None` for an unknown token.
    pub async fn dns_endpoint(&self, token: &Token) -> io::Result<Option<DnsEndpoint>> {
        match self.shared.routes.get(token.as_str()) {
            Some(route) => dns::open(route, self.shared.resolver.clone())
                .await
                .map(Some),
            None => Ok(None),
        }
    }
}
