//! Engine builds of the service:
//! - [`store`]: installed engines, `<data>/engines/<channel>-<version>[-lb<build>]/install.json`, side by side;
//!   `LB_ENGINE_EXECUTABLE` overrides the choice with one executable (development and tests);
//! - [`channel`]: the release channel — `channel.json` lists signed `lbe/1` manifests (`docs/engines.md`); a
//!   manifest counts only when a built-in release key signed it ([`release_keys`]);
//! - [`download`]: an asset fetched with its size and SHA-256 checked; [`unpack`]: a zip unpacked safely;
//! - [`install`]: a release or a local development build put in place without touching the installed ones;
//! - [`widevine`]: Google's Widevine CDM, fetched from Google's component update server and given to hosts.

#![forbid(unsafe_code)]

pub mod channel;
pub mod download;
pub mod error;
pub mod install;
pub mod release_keys;
pub mod store;
pub mod unpack;
pub mod versions;
pub mod widevine;

pub use channel::ReleaseChannel;
pub use error::{UpdateError, UpdateProblem};
pub use store::{ENGINE_EXECUTABLE, EXECUTABLE_OVERRIDE, EngineInstall, EngineStore, NoEngine};
