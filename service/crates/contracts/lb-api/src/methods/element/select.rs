//! `element.select`.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::common::selectors::{ElementLocator, PageId, ProfileSelector};

lb_rpc::method!(
    /// Chooses options of a `<select>` by value or label, through the native picker.
    ElementSelect, "element.select", SelectParams => SelectResult
);

/// Params of `element.select`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SelectParams {
    /// The profile.
    pub profile: ProfileSelector,
    /// The page; absent means the active page.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub page: Option<PageId>,
    /// The element.
    pub element: ElementLocator,
    /// Values or labels of the options.
    #[schemars(length(min = 1))]
    pub values: Vec<String>,
    /// Time to wait for the element to become actionable (5 s by default).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub timeout_ms: Option<u32>,
}

/// Result of `element.select`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SelectResult {
    /// Values of the selected options.
    pub selected: Vec<String>,
}
