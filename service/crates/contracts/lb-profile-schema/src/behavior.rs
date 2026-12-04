//! How input reaches the page.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// Input behaviour of a profile.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Behavior {
    /// How pointer and keyboard actions of the API become input events.
    #[serde(default)]
    pub input: InputMode,
}

/// How actions become input events.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum InputMode {
    /// Human-like paths, timings and typing rhythm, deterministic from the seed.
    #[default]
    Natural,
    /// Events exactly as requested, without added movement or delays.
    Direct,
}
