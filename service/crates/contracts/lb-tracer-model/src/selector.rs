//! Selectors that find a node again.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// A selector of a node. Several are given, best first: unique ones before others, stable attributes (`id`,
/// `data-testid`, `name`) before positions.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Selector {
    /// Language.
    pub kind: SelectorKind,
    /// The selector, relative to its frame's document (and shadow root).
    pub value: String,
    /// It matches only this node.
    pub unique: bool,
}

/// Selector language.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
#[allow(missing_docs)]
pub enum SelectorKind {
    Css,
    Xpath,
}
