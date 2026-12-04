//! `element.click`.

use lb_rpc::Empty;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::common::input::{Modifier, MouseButton};
use crate::common::selectors::{ElementLocator, PageId, ProfileSelector};

lb_rpc::method!(
    /// Scrolls the element into view, moves the pointer to it and clicks (native input, natural mode by default);
    /// `not_actionable` when it is hidden, covered or disabled.
    ElementClick, "element.click", ClickParams => Empty
);

/// Params of `element.click`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ClickParams {
    /// The profile.
    pub profile: ProfileSelector,
    /// The page; absent means the active page.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub page: Option<PageId>,
    /// The element.
    pub element: ElementLocator,
    /// Button.
    #[serde(default)]
    pub button: MouseButton,
    /// 2 for a double click.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(range(min = 1, max = 3))]
    pub click_count: Option<u8>,
    /// Held modifiers.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub modifiers: Vec<Modifier>,
    /// Time to wait for the element to become actionable (5 s by default).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub timeout_ms: Option<u32>,
}
