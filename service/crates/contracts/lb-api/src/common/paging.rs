//! Paged lists (profiles and proxies may number in the tens of thousands).

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// Opaque position in a list, returned as `next` and passed back as `after`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(transparent)]
pub struct Cursor(#[schemars(length(min = 1, max = 256))] pub String);

/// Default number of rows of a page.
pub const DEFAULT_LIMIT: u32 = 100;

/// Largest number of rows of a page.
pub const MAX_LIMIT: u32 = 1000;
