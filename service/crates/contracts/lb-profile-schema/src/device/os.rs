//! Operating system.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// The operating system the profile presents.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Os {
    /// OS family.
    pub name: OsName,
    /// Marketing version: `10` or `11` for Windows, the major version (`14`, `15`, `26`) for macOS.
    pub version: OsVersion,
    /// Build: the Windows build number (`26100`) or the full macOS version (`15.5.0`).
    pub build: OsBuild,
    /// Processor architecture.
    pub arch: CpuArch,
    /// Bitness of the browser build; 64 unless a 32-bit browser on 64-bit Windows is modelled.
    #[serde(default = "default_bitness")]
    #[schemars(extend("enum" = [32, 64]))]
    pub bitness: u8,
}

fn default_bitness() -> u8 {
    64
}

/// OS family.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum OsName {
    /// Microsoft Windows.
    Windows,
    /// Apple macOS.
    Macos,
}

/// Marketing version of the OS: one or two numbers.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(transparent)]
pub struct OsVersion(#[schemars(regex(pattern = r"^[0-9]{1,2}(\.[0-9]{1,2})?$"))] pub String);

/// Build of the OS: one to four dot-separated numbers.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(transparent)]
pub struct OsBuild(#[schemars(regex(pattern = r"^[0-9]{1,6}(\.[0-9]{1,6}){0,3}$"))] pub String);

/// Processor architecture.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum CpuArch {
    /// x86-64.
    X86_64,
    /// ARM64 (Apple Silicon, Windows on ARM).
    Arm64,
}
