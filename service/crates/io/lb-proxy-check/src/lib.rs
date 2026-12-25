//! Checks of proxies (plan §6.4): whether a proxy answers and how fast, its exit IP and place, whether it relays UDP,
//! whether it resolves names itself, IPv6 ([`check`]); where a route leaves ([`route_exit`]); the rotation link of
//! mobile proxies ([`rotate`]).

#![forbid(unsafe_code)]

pub mod check;
pub mod rotate;
pub mod route;

pub use check::{Setup, check};
pub use rotate::rotate;
pub use route::{Asked, route_exit};
