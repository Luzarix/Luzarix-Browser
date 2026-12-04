//! Processor.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// The processor the profile presents.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Cpu {
    /// Logical cores (`navigator.hardwareConcurrency`).
    #[schemars(range(min = 1, max = 256))]
    pub cores: u16,
}
