//! The `lba/1` API server: JSON-RPC lines over the service's endpoint ([`server`]), one task per connection
//! ([`connection`]) with pipelined requests, the session ([`session`]), a typed method table ([`dispatch`]), event
//! fan-out ([`events`]) and answered request ids ([`request_ids`]). Network clients come over a WebSocket
//! ([`network`]), when the user allows it.
//!
//! The server knows no method itself except `session.hello`: the service registers its handlers in a
//! [`dispatch::MethodTable`].

#![forbid(unsafe_code)]

pub mod access;
mod answers;
mod connection;
pub mod dispatch;
pub mod errors;
pub mod events;
pub mod framing;
pub mod network;
pub mod request_ids;
pub mod server;
pub mod session;
mod terms;
mod transport;
mod writer;

pub use access::Access;
pub use dispatch::{CallContext, HandlerFuture, MethodTable};
pub use events::{EventHub, Gate};
pub use network::{NetworkAccess, NetworkSettings};
pub use server::Server;
pub use terms::Limits;
