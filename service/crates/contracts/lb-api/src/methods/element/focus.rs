//! `element.focus`.

use lb_rpc::Empty;

use crate::common::selectors::ElementTarget;

lb_rpc::method!(
    /// Gives the element keyboard focus (by a click, or Tab for elements a click would activate).
    ElementFocus, "element.focus", ElementTarget => Empty
);
