//! State words of a node in the text form, in a fixed order.

use crate::node::{Checked, Node};
use crate::text_form::quoted;

/// Words that describe a node's state: `checked`, `disabled`, `focused`, `expanded`, `value="…"`, `offscreen`, …
pub(crate) fn state_words(node: &Node) -> Vec<String> {
    let state = &node.state;
    let mut words = Vec::new();
    let flags = [
        (state.selected, "selected"),
        (state.disabled, "disabled"),
        (state.focused, "focused"),
        (state.readonly, "readonly"),
        (state.required, "required"),
        (state.invalid, "invalid"),
    ];
    match state.checked {
        Some(Checked::True) => words.push("checked".to_string()),
        Some(Checked::False) => words.push("unchecked".to_string()),
        Some(Checked::Mixed) => words.push("mixed".to_string()),
        None => {}
    }
    match state.expanded {
        Some(true) => words.push("expanded".to_string()),
        Some(false) => words.push("collapsed".to_string()),
        None => {}
    }
    words.extend(
        flags
            .iter()
            .filter(|(on, _)| *on)
            .map(|(_, word)| word.to_string()),
    );
    if let Some(value) = state.value.as_deref() {
        words.push(format!("value={}", quoted(value)));
    }
    if let Some(geometry) = node.geometry {
        if geometry.visible_ratio == 0.0 {
            words.push("offscreen".to_string());
        } else if geometry.occluded {
            words.push("covered".to_string());
        }
    }
    words
}
