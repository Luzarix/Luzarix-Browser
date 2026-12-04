//! The service's side of `lbc/1`: accepts an engine host on its channel (one-time token and process id checked in
//! `host.hello`), then calls its methods and receives its events.

#![forbid(unsafe_code)]

mod hello;
mod link;

pub use hello::{HostHello, accept};
pub use link::{EngineEvent, EngineLink};

/// Time an engine call may take before it fails with `timeout`.
pub const CALL_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(60);
