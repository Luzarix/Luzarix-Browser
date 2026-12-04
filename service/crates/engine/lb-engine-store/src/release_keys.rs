//! The release keys and the release channel built into the service.
//!
//! The private half of the release key lives only in the Secrets vault and the release pipeline; its public half is
//! compiled in here. Until the key exists (stage C publishes the first release) the list is empty and no release
//! manifest is accepted: only local development builds can be installed.

use crate::store::PublicKey;

/// Public halves of the release keys (Ed25519, 32 bytes). Empty until the first release key is made.
pub const RELEASE_KEYS: &[PublicKey] = &[];

/// URL of the release channel's `channel.json`. None until releases are published (stage C).
pub const RELEASE_CHANNEL_URL: Option<&str> = None;

/// Environment variable with another channel URL (a mirror or a test channel); manifests still need a release key.
pub const CHANNEL_VARIABLE: &str = "LB_ENGINE_CHANNEL";

/// The channel URL of this process: the variable, else the built-in one.
pub fn channel_url() -> Option<String> {
    std::env::var(CHANNEL_VARIABLE)
        .ok()
        .or_else(|| RELEASE_CHANNEL_URL.map(str::to_owned))
}
