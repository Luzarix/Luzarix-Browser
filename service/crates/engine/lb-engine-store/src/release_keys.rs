//! The release keys and the release channel built into the service.
//!
//! The private half of the release key lives only in the Secrets vault and the release pipeline (the repository secret
//! `LB_RELEASE_SEED`); its public half is compiled in here. A release manifest that no key of this list signed is
//! refused.

use crate::store::PublicKey;

/// Public halves of the release keys (Ed25519, 32 bytes). A second key is added here before the first one is retired,
/// so that installed services trust both while engines move to the new one.
pub const RELEASE_KEYS: &[PublicKey] = &[[
    0x76, 0x35, 0x4e, 0xa7, 0xf3, 0xf9, 0xc3, 0xae, 0xb7, 0x06, 0xed, 0x05, 0x0e, 0xf8, 0x6e, 0xa0,
    0x37, 0x1c, 0xee, 0xc1, 0xf2, 0x3a, 0x81, 0x64, 0x69, 0x40, 0x0a, 0x5f, 0xe0, 0xdb, 0x5e, 0xe5,
]];

/// URL of the release channel's `channel.json`: the rolling release `engine-channel` of the project's repository.
pub const RELEASE_CHANNEL_URL: Option<&str> = Some(
    "https://github.com/Luzarix/Luzarix-Browser/releases/download/engine-channel/channel.json",
);

/// Environment variable with another channel URL (a mirror or a test channel); manifests still need a release key.
pub const CHANNEL_VARIABLE: &str = "LB_ENGINE_CHANNEL";

/// The channel URL of this process: the variable, else the built-in one.
pub fn channel_url() -> Option<String> {
    std::env::var(CHANNEL_VARIABLE)
        .ok()
        .or_else(|| RELEASE_CHANNEL_URL.map(str::to_owned))
}
