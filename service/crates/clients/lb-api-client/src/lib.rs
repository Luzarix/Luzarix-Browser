//! Rust client of `lba/1`: connects to the service of the current user (starting `lbd` when none runs), says hello,
//! calls typed methods and receives the events it asked for.

#![forbid(unsafe_code)]

mod client;
mod start;

pub use client::{ApiClient, CallError};
pub use start::{CONNECT_TIMEOUT, LBD_VARIABLE, can_start_service, connect};
