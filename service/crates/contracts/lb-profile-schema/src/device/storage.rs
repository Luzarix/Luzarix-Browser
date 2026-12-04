//! Disk size.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// Disk size in GB; the storage quota (`navigator.storage.estimate()`) follows from it.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, JsonSchema,
)]
#[serde(transparent)]
pub struct StorageGb(#[schemars(range(min = 16, max = 65536))] pub u32);
