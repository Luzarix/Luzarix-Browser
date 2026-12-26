//! A fake engine host: speaks `lbc/1` like the real engine, keeps everything in memory, and can fail on request.
//!
//! It connects to the channel named by `LUZARIX_BROWSER_CONTROL_CHANNEL`, proves itself with
//! `LUZARIX_BROWSER_CONTROL_TOKEN` in `host.hello`, sends `host.ready`, then answers the service. Pages load the
//! recorded page models of `service/tests/fixtures/pages/` by URL. `script.evaluate` of `fake:inputs` returns the
//! input events it received; the page follows them a little ([`page_view`]). `frames.open` writes test frames into a real ring ([`frames`]). `LB_FAKE_ENGINE_FAULT`
//! injects failures ([`faults`]).

#![forbid(unsafe_code)]

mod card;
pub mod channel;
pub mod dispatch;
pub mod extensions;
pub mod faults;
pub mod fixtures;
pub mod frames;
mod handlers;
pub mod model_lookup;
pub mod page_view;
mod parity;
pub mod state;

pub use channel::run;
pub use state::Engine;

/// Version the fake engine claims.
pub const FAKE_VERSION: &str = "158.0.8127.107";
