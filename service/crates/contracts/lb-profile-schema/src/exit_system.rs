//! The system of the device a route leaves by. A site reads it from the TCP handshake (TTL, order of the options): a
//! proxy ends the browser's connection and opens its own, so the site sees the proxy's device under a page that says
//! Windows or macOS.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::device::os::OsName;

/// The family of systems whose TCP handshake a site sees.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum ExitSystem {
    /// Microsoft Windows.
    Windows,
    /// Linux and Android: routers, servers, phones, TV boxes.
    Linux,
    /// macOS and iOS.
    Apple,
}

impl ExitSystem {
    /// Whether a computer with `os` could have made this handshake itself.
    pub fn fits(self, os: OsName) -> bool {
        matches!(
            (self, os),
            (ExitSystem::Windows, OsName::Windows) | (ExitSystem::Apple, OsName::Macos)
        )
    }

    /// Its name as people know it, the same in every language.
    pub fn name(self) -> &'static str {
        match self {
            ExitSystem::Windows => "Windows",
            ExitSystem::Linux => "Linux / Android",
            ExitSystem::Apple => "macOS / iOS",
        }
    }
}
