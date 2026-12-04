//! Changes of a page model between two revisions.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::frame::Frame;
use crate::node::{Node, NodeRef};

/// Changes from revision `from` to revision `to`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ModelDiff {
    /// Revision the changes start from.
    pub from: u64,
    /// Revision they lead to.
    pub to: u64,
    /// Too many changes, or a new document: take a new snapshot instead.
    #[serde(default)]
    pub reset: bool,
    /// New URL of the main frame.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    /// New title.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// New frames.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub frames_added: Vec<Frame>,
    /// Removed frames (with all their nodes).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub frames_removed: Vec<u32>,
    /// New nodes, in document order.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub added: Vec<Node>,
    /// Changed nodes, each in full.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub changed: Vec<Node>,
    /// Removed nodes.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub removed: Vec<NodeRef>,
}
