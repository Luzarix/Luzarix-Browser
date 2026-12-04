//! Diagnostics of Luzarix Browser.
//!
//! - [`logging`]: `tracing` to JSON lines (time, level, component, span fields such as `profile_id` and
//!   `request_id`, message) in `<data>/logs/`, rotated by size ([`rotating_file`], 10 files × 10 MB);
//! - [`secret`]: [`Secret<T>`](secret::Secret), a value that never appears in `Debug` output and has no `Display`;
//!   logs record secrets only as present or absent;
//! - [`diag_bundle`]: a zip for support (logs, versions, settings without secrets), with [`redact`] as a second line
//!   of defence.

#![forbid(unsafe_code)]

pub mod diag_bundle;
pub mod logging;
pub mod redact;
pub mod rotating_file;
pub mod secret;

pub use secret::Secret;
