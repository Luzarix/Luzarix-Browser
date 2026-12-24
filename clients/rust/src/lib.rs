//! Luzarix Browser for Rust programs. A thin layer over the crates the service itself uses:
//!
//! - [`connect`] gives a [`Browser`] (typed calls of the API `lba/1`, starting `lbd` when none runs) and its
//!   [`Events`];
//! - [`frames`] reads the pictures of a page from shared memory or shared GPU textures;
//! - [`view`] turns the mouse and the keyboard of a window that shows those pictures into input of the page.
//!
//! ```no_run
//! use luzarix_browser::api::common::selectors::{ProfileSelector, ProfileTarget};
//! use luzarix_browser::api::methods::profiles::start::{ProfileStartParams, ProfilesStart};
//! use luzarix_browser::api::methods::profiles::get::ProfilesGet;
//!
//! # async fn run() -> Result<(), Box<dyn std::error::Error>> {
//! let (browser, _events) = luzarix_browser::connect("my-program/1.0", &["profile.state"]).await?;
//! let profile = ProfileSelector("Shop".into());
//! let info = browser.call::<ProfilesGet>(&ProfileTarget { profile }).await?;
//! println!("{:?}", info.status);
//! # Ok(())
//! # }
//! ```

#![forbid(unsafe_code)]

mod browser;
mod events;
pub mod frames;
pub mod view;

pub use browser::{Browser, connect, connect_running};
pub use events::{Event, Events};

/// Params, results and event payloads of every method of the API.
pub use lb_api as api;
pub use lb_api_client::{CONNECT_TIMEOUT, CallError, LBD_VARIABLE};
/// What names a method and an event type on the wire.
pub use lb_rpc::{Event as EventPayload, Method};
/// The native screen window (Windows): draws pictures with Direct3D 11 and reports the mouse and the keyboard.
pub use lb_screen as screen;
