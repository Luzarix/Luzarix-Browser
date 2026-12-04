//! `element.type`.

use lb_rpc::Empty;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::common::selectors::{ElementLocator, PageId, ProfileSelector};

lb_rpc::method!(
    /// Focuses the element (by a click) and types text into it.
    ElementType, "element.type", TypeParams => Empty
);

/// Params of `element.type`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct TypeParams {
    /// The profile.
    pub profile: ProfileSelector,
    /// The page; absent means the active page.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub page: Option<PageId>,
    /// The element.
    pub element: ElementLocator,
    /// The text.
    #[schemars(length(max = 65536))]
    pub text: String,
    /// Select and delete the current value first.
    #[serde(default)]
    pub clear: bool,
    /// Key by key with natural timing; the profile's behaviour by default.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub humanize: Option<bool>,
    /// Time to wait for the element to become actionable (5 s by default).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub timeout_ms: Option<u32>,
}
