//! Keyboard layout.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// A keyboard layout: a language and region (`en-US`, `ru-RU`), optionally a variant (`en-US-dvorak`).
///
/// It drives `navigator.keyboard.getLayoutMap()` and the `code` / `key` pairs of input events.
#[derive(
    Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, JsonSchema,
)]
#[serde(transparent)]
pub struct KeyboardLayout(
    #[schemars(regex(pattern = r"^[a-z]{2,3}-[A-Z]{2}(-[a-z0-9]{2,16})?$"))] pub String,
);
