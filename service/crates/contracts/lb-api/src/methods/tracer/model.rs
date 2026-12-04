//! Page model values in results: documents of the page model contract `lbt/1` (`docs/tracer.md`).

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// A page model document of `lbt/1`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(transparent)]
pub struct PageModel(pub serde_json::Value);

/// A node of the page model (`lbt/1`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(transparent)]
pub struct ModelNode(pub serde_json::Value);

/// Changes of the page model since a revision (`lbt/1`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(transparent)]
pub struct ModelDiff(pub serde_json::Value);

/// A query of the page model (`lbt/1`): CSS, XPath, text, or role and name.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(transparent)]
pub struct ModelQuery(pub serde_json::Value);
