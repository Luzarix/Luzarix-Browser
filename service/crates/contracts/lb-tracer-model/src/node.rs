//! Nodes of the page model.

use std::collections::BTreeMap;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::geometry::NodeGeometry;
use crate::selector::Selector;

/// Reference of a node: `f<frame>:n<node>`, stable while its document lives.
#[derive(
    Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, JsonSchema,
)]
#[serde(transparent)]
pub struct NodeRef(#[schemars(regex(pattern = r"^f[0-9]+:n[0-9]+$"))] pub String);

/// Attribute names the model keeps.
pub const ATTRIBUTE_PATTERN: &str =
    r"^(id|name|type|href|src|alt|placeholder|title|for|role|data-testid|aria-[a-z]+)$";

/// An element or a text run of a page.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Node {
    /// Reference.
    #[serde(rename = "ref")]
    pub node_ref: NodeRef,
    /// Parent node; absent for the root of a frame.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parent: Option<NodeRef>,
    /// ARIA role (`button`, `link`, `textbox`, …), `generic` for an element without one, `text` for a text run.
    pub role: String,
    /// Accessible name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Lowercase tag name; absent for a text run.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tag: Option<String>,
    /// Own text, whitespace collapsed: whole in scope `text`, at most 1000 characters in the others.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    /// A subset of attributes: `id`, `name`, `type`, `href`, `src`, `alt`, `placeholder`, `title`, `for`, `role`,
    /// `data-testid`, `aria-*`.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    #[schemars(extend("propertyNames" = { "pattern": ATTRIBUTE_PATTERN }))]
    pub attributes: BTreeMap<String, String>,
    /// State of a form control or a widget.
    #[serde(default, skip_serializing_if = "NodeState::is_plain")]
    pub state: NodeState,
    /// Geometry; absent for a node without a box.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub geometry: Option<NodeGeometry>,
    /// What can be done with it.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub actions: Vec<Action>,
    /// Inside a shadow tree of this kind.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shadow: Option<ShadowKind>,
    /// Selectors that find it, best first.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub selectors: Vec<Selector>,
}

/// State of a node.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct NodeState {
    /// Current value of a form control (passwords are never reported: `"••••"` when not empty).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub value: Option<String>,
    /// Checked state of a checkbox, radio button or switch.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub checked: Option<Checked>,
    /// Selected (an option, a tab).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub selected: bool,
    /// Expanded (`true`) or collapsed (`false`) for an expandable widget.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expanded: Option<bool>,
    /// Disabled.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub disabled: bool,
    /// Has keyboard focus.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub focused: bool,
    /// Accepts typing.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub editable: bool,
    /// Read only.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub readonly: bool,
    /// Required.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub required: bool,
    /// Fails its validation.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub invalid: bool,
}

impl NodeState {
    /// `true` when nothing is set (the member is then left out).
    pub fn is_plain(&self) -> bool {
        *self == Self::default()
    }
}

/// Checked state.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
#[allow(missing_docs)]
pub enum Checked {
    True,
    False,
    Mixed,
}

/// An action the element accepts (through native input).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
#[allow(missing_docs)]
pub enum Action {
    Click,
    Type,
    Select,
    Hover,
    Focus,
    Scroll,
    Upload,
}

/// Kind of shadow tree.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
#[allow(missing_docs)]
pub enum ShadowKind {
    Open,
    Closed,
}
