//! The `lba/1` API server: JSON-RPC lines over the service's endpoint ([`server`]), one task per connection
//! ([`connection`]) with pipelined requests, the session ([`session`]), a typed method table ([`dispatch`]), event
//! fan-out ([`events`]) and answered request ids ([`request_ids`]).
//!
//! The server knows no method itself except `session.hello`: the service registers its handlers in a
//! [`dispatch::MethodTable`].

#![forbid(unsafe_code)]

pub mod connection;
pub mod dispatch;
pub mod errors;
pub mod events;
pub mod framing;
pub mod request_ids;
pub mod server;
pub mod session;

pub use dispatch::{CallContext, HandlerFuture, MethodTable};
pub use events::{EventHub, Gate};
pub use server::Server;
