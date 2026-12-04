//! The empty object.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// `{}`: params of a method that takes none (the member may also be left out), or the result of a method that
/// returns nothing.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Empty {}
