//! `element.scroll_into_view`.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::common::geometry::Rect;
use crate::common::selectors::ElementTarget;

lb_rpc::method!(
    /// Scrolls (with the wheel, as a user would) until the element is in view.
    ElementScrollIntoView, "element.scroll_into_view", ElementTarget => ElementBox
);

/// Where an element is.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ElementBox {
    /// Its rectangle in the viewport.
    pub rect: Rect,
}
