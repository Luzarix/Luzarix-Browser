//! Keyboard layouts: `navigator.keyboard.getLayoutMap()` of a layout.

use std::collections::BTreeMap;

use lb_profile_schema::catalog_ref::SetId;
use serde::{Deserialize, Serialize};

use super::{Source, record};

/// A keyboard layout.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct KeyboardLayoutRecord {
    /// Id (`windows/ru-RU`).
    pub id: SetId,
    /// Version of its values.
    pub version: u32,
    /// Origin.
    pub source: Source,
    /// Key by `KeyboardEvent.code`.
    pub keys: BTreeMap<String, String>,
}
record!(KeyboardLayoutRecord);
