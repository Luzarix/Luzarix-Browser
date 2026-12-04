//! Touch input.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// Touch points (`navigator.maxTouchPoints`); the `pointer` and `hover` media features and touch events follow.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Default, Serialize, Deserialize, JsonSchema,
)]
#[serde(transparent)]
pub struct TouchPoints(#[schemars(range(max = 20))] pub u8);
