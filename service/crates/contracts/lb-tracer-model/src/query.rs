//! Queries of the page model.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// What `tracer.query` and element locators look for; every frame and shadow tree is searched.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum Query {
    /// A CSS selector (applied in every frame and open or closed shadow tree).
    Css(#[schemars(length(min = 1, max = 4096))] String),
    /// An XPath expression (applied in every frame).
    Xpath(#[schemars(length(min = 1, max = 4096))] String),
    /// Nodes whose text or accessible name contains (or, `exact`, equals) the text, ignoring case and extra spaces.
    Text(TextQuery),
    /// Nodes of a role, optionally with an accessible name.
    Role(RoleQuery),
}

/// A text query.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct TextQuery {
    /// The text.
    #[schemars(length(min = 1, max = 1024))]
    pub text: String,
    /// Equal instead of contained.
    #[serde(default)]
    pub exact: bool,
}

/// A role query.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RoleQuery {
    /// ARIA role.
    pub role: String,
    /// Accessible name (contained, ignoring case).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}
