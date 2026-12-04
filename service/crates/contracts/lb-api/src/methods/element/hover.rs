//! `element.hover`.

use lb_rpc::Empty;

use crate::common::selectors::ElementTarget;

lb_rpc::method!(
    /// Moves the pointer onto the element.
    ElementHover, "element.hover", ElementTarget => Empty
);
