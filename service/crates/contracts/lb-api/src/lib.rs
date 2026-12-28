//! `lba/1` — the service API of Luzarix Browser: what clients (the manager, `lbctl`, client libraries, the MCP
//! server, third-party applications) send to the per-user service `lbd`.
//!
//! Pure data: the envelope and errors, one module per method group with one file per method (marker type, params,
//! result), the events, and the JSON Schema generated from them (`docs/reference/api.schema.json`, [`api_schema`]) with the
//! tables `x-lba-methods` and `x-lba-events`.
//!
//! Adding a method: a new file in `methods/<group>/` declaring it with [`lb_rpc::method!`], plus one line in the
//! group's `METHODS` table.

#![forbid(unsafe_code)]

pub mod common;
pub mod envelope;
pub mod errors;
pub mod events;
pub mod local_only;
pub mod methods;
pub mod session;
pub mod tables;

pub use envelope::{Message, Response};
pub use errors::{ErrorData, ErrorKind, ErrorObject};
pub use tables::{api_schema, api_schema_text};

/// Version of the API that `docs/reference/api.md` describes.
pub const API_VERSION: &str = "1.0";
