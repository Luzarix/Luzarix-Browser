//! Installed memory.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// Installed memory in GB; `navigator.deviceMemory` and its header are derived from it the way Chrome rounds them.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, JsonSchema,
)]
#[serde(transparent)]
pub struct MemoryGb(#[schemars(range(min = 1, max = 2048))] pub u16);
