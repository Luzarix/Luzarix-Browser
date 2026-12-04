//! Frames of a page.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::node::NodeRef;

/// A frame (the main frame or an iframe, cross-origin ones included).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Frame {
    /// Index in the page model: the `f<index>` of its node references; 0 is the main frame.
    pub index: u32,
    /// Index of the parent frame; absent for the main frame.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parent: Option<u32>,
    /// The `<iframe>` element that holds it, in the parent frame.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub owner: Option<NodeRef>,
    /// URL.
    pub url: String,
    /// Origin (`https://ads.example`).
    pub origin: String,
    /// Its origin differs from the main frame's.
    #[serde(default)]
    pub cross_origin: bool,
    /// Frame name, when it has one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}
