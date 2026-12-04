//! JSON-RPC 2.0 base shared by the protocols of Luzarix Browser: the service API `lba/1` and the engine control
//! `lbc/1`. One JSON message per line; requests carry an `id`, events carry none.
//!
//! A protocol is a list of methods and events. Each method is a marker type implementing [`Method`] (wire name,
//! params, result); each event implements [`Event`]. A protocol lists them in [`CatalogEntry`] tables, from which the
//! `x-<protocol>-methods` and `x-<protocol>-events` tables of its JSON Schema are generated ([`catalog_table`]).

#![forbid(unsafe_code)]

pub mod catalog;
pub mod empty;
pub mod envelope;
pub mod id;
pub mod method;

pub use catalog::{CatalogEntry, catalog_table};
pub use empty::Empty;
pub use envelope::{Message, Notification, Outcome, Request, Response};
pub use id::{Id, JsonRpcVersion, RequestId};
pub use method::{Event, Method};
