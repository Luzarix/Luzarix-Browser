//! The parity tool (plan §7.6): the signals a page can read about its browser, collected by one script in an
//! isolated world over `lba/1` (`script.evaluate`, no CDP), and a comparison of two collections — a profile in
//! `visible` and in `offscreen` mode must not differ; the profile "like this computer" against real Chrome of the
//! same version may differ only in the deterministic noise.
//!
//! [`collect`] builds the call and reads its answer, [`diff`] compares and reports. The command line is `lb-parity`.

#![forbid(unsafe_code)]

pub mod collect;
pub mod diff;

pub use collect::{Signals, request, signals};
pub use diff::{Difference, Options, Report, compare};
