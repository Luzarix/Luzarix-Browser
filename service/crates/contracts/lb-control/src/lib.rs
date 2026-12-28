//! `lbc/1` — the engine control contract of Luzarix Browser: the channel between the service `lbd` and each engine
//! host (one `luzarix-browser` process tree running one profile, or several in the pooled mode).
//!
//! The service is the only client of an engine. The contract has these parts:
//! - [`host`]: the host's own lifecycle (`host.hello` from the engine, then stats, log levels, shutdown, crash and
//!   warning events);
//! - [`contexts`]: one browser context per profile, opened with the resolved device model ([`model`]), the network
//!   route and the profile's data key ([`route`]), and flushed, compacted or fingerprinted ([`digest`]) for transfer;
//! - [`extensions`]: the extensions of an open profile, installed from folders the service laid into it;
//! - [`cdp`]: DevTools clients of a profile, their messages passed on unread;
//! - [`passthrough`]: the page-level groups of `lba/1` (pages, input, tracer, element, frames, …), served by the
//!   engine with the very same types. In `lbc/1` their `profile` member always holds the profile's id.
//!
//! The JSON Schema `docs/reference/control.schema.json` is generated from these types ([`control_schema`]).

#![forbid(unsafe_code)]

pub mod carry;
pub mod cdp;
pub mod contexts;
pub mod digest;
pub mod element;
pub mod extensions;
pub mod host;
pub mod marked;
pub mod model;
pub mod passthrough;
pub mod route;
pub mod tables;

pub use tables::{control_schema, control_schema_text};

/// Version of the contract that `docs/reference/control.md` describes.
pub const CONTROL_VERSION: &str = "1.0";

/// Environment variable with the name of the host's control pipe (or socket).
pub const ENV_CHANNEL: &str = "LUZARIX_BROWSER_CONTROL_CHANNEL";

/// Environment variable with the host's one-time token.
pub const ENV_TOKEN: &str = "LUZARIX_BROWSER_CONTROL_TOKEN";

/// Environment variable with the anisotropic filtering (`2`, `4`, `8` or `16`) the host's graphics driver forces on
/// everything it draws (ADR 0012); absent: the driver's default. The host's GPU process reads it at its start.
pub const ENV_ANISOTROPIC_FILTERING: &str = "LUZARIX_ANISOTROPIC_FILTERING";
