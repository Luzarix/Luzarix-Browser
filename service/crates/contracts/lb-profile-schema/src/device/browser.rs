//! Browser brand and version.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// The browser the profile presents.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Browser {
    /// Brand in the user agent and Client Hints.
    #[serde(default)]
    pub brand: BrowserBrand,
    /// Claimed version.
    #[serde(default)]
    pub version: BrowserVersion,
}

/// Browser brand.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum BrowserBrand {
    /// Google Chrome.
    #[default]
    Chrome,
}

/// Claimed browser version.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum BrowserVersion {
    /// Always the version of the engine that runs the profile.
    #[default]
    Engine,
}
