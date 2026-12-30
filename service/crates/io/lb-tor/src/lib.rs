//! Ways through the Tor network (ADR 0029). The program has one client of the network, [`Tor`]: it connects when the
//! first profile needs it and rests when none does. A profile has a way of its own, [`TorWay`]: one circuit for all its
//! connections, so a site sees one address for as long as the circuit lives, and no two profiles share one.
//!
//! A way knows nothing of direct connections. While there is no circuit nothing is opened: a connection waits for one or
//! fails.
//!
//! What the client has to be able to do is [`network::Network`]; [`arti::ArtiNetwork`] is the real one, the Tor
//! Project's own client for programs.

#![forbid(unsafe_code)]

pub mod arti;
mod client;
mod countries;
pub mod network;
mod prompt;
mod slot;
mod way;

pub use client::{Limits, Tor, Use};
pub use way::{Place, TorWay};
