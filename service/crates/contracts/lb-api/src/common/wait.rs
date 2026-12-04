//! Waiting for a page to load.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// When a navigation counts as done.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum WaitUntil {
    /// The response started to arrive and the document was committed.
    Commit,
    /// `DOMContentLoaded`.
    DomContentLoaded,
    /// `load`.
    #[default]
    Load,
    /// `load` and no network request for 500 ms.
    NetworkIdle,
}

/// Default time limit of a navigation in milliseconds.
pub const DEFAULT_NAVIGATION_TIMEOUT_MS: u32 = 30_000;
