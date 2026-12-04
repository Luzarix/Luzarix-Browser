//! `"auto"` or a value the user pins.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// The literal `"auto"`: the service resolves the value when the profile starts and pins it in `state.json`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Auto {
    /// Resolved by the service.
    #[default]
    Auto,
}

/// A setting that is either `"auto"` (resolved by the service) or a value pinned by the user.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(untagged)]
#[schemars(rename = "AutoOr_{T}")]
pub enum AutoOr<T> {
    /// Resolved by the service.
    Auto(Auto),
    /// Pinned by the user.
    Value(T),
}

impl<T> Default for AutoOr<T> {
    fn default() -> Self {
        Self::Auto(Auto::Auto)
    }
}

impl<T> AutoOr<T> {
    /// The pinned value, or `None` for `"auto"`.
    pub fn value(&self) -> Option<&T> {
        match self {
            Self::Auto(_) => None,
            Self::Value(value) => Some(value),
        }
    }

    /// `true` for `"auto"`.
    pub fn is_auto(&self) -> bool {
        matches!(self, Self::Auto(_))
    }
}
