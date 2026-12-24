//! Keyboard layouts: `navigator.keyboard.getLayoutMap()` of a layout, and what each of its keys types.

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
    /// The keyboards (`device.keyboard`) that have this layout; none in a record of a collector.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub locales: Vec<String>,
    /// Key by `KeyboardEvent.code`.
    pub keys: BTreeMap<String, String>,
    /// What the keys type; absent in a record of a collector, which only sees `keys`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub typing: Option<Typing>,
}
record!(KeyboardLayoutRecord);

/// What the writing keys of a layout type.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Typing {
    /// Keys by `KeyboardEvent.code`.
    pub keys: BTreeMap<String, TypedKey>,
    /// Accent of a dead key → the character typed after it → what both give.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub dead: BTreeMap<char, BTreeMap<char, char>>,
}

/// One writing key.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TypedKey {
    /// The Windows virtual key (`KeyboardEvent.keyCode`).
    pub vk: u8,
    /// Characters plain, with Shift, with AltGr and with both.
    pub types: Vec<Option<char>>,
    /// The levels of `types` that are dead: they type nothing until the next key.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub dead: Vec<usize>,
}
