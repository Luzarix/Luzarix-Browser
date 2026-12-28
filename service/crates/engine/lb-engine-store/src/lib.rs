//! Engine builds of the service:
//! - [`store`]: installed engines, `<data>/engines/<channel>-<version>[-lb<build>]/install.json`, side by side;
//!   `LB_ENGINE_EXECUTABLE` overrides the choice with one executable (development and tests);
//! - [`channel`]: the release channel — `channel.json` lists signed `lbe/1` manifests (`docs/reference/engines.md`); a
//!   manifest counts only when a built-in release key signed it ([`release_keys`]);
//! - [`download`]: an asset fetched with its size and SHA-256 checked; [`unpack`]: a zip unpacked safely;
//! - [`install`]: a release or a local development build put in place without touching the installed ones;
//! - [`rollout`]: which release a profile runs on now, step by step (ADR 0019); [`withdrawn`]: the releases that were
//!   taken back;
//! - [`component`]: a component of Google's component update server, fetched as Chromium fetches it and given to
//!   hosts: [`widevine`] (Google's Widevine CDM), [`translate_kit`] (Chrome's on-device translation) and
//!   [`trust_tokens`] (the keys of the sites that give out Private State Tokens).

#![forbid(unsafe_code)]

pub mod channel;
pub mod component;
pub mod download;
pub mod error;
pub mod install;
pub mod release_keys;
pub mod rollout;
pub mod store;
pub mod translate_kit;
pub mod trust_tokens;
pub mod unpack;
pub mod versions;
pub mod widevine;
pub mod withdrawn;

pub use channel::ReleaseChannel;
pub use error::{UpdateError, UpdateProblem};
pub use rollout::Rollout;
pub use store::{ENGINE_EXECUTABLE, EXECUTABLE_OVERRIDE, EngineInstall, EngineStore, NoEngine};
