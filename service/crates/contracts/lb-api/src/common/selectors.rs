//! How a call names a profile, a page and an element.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// A profile by id or by exact name; an id is matched first.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(transparent)]
pub struct ProfileSelector(#[schemars(length(min = 1, max = 128))] pub String);

/// Params that name one profile.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ProfileTarget {
    /// The profile.
    pub profile: ProfileSelector,
}

/// Params that change a profile another client may own.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ProfileAction {
    /// The profile.
    pub profile: ProfileSelector,
    /// Act on a profile created by another client.
    #[serde(default)]
    pub force: bool,
}

/// Id of a page (tab) of a running profile, unique within the profile while it runs.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(transparent)]
pub struct PageId(#[schemars(regex(pattern = r"^[A-Za-z0-9_-]{1,64}$"))] pub String);

/// Params that name a page; without `page` the active page of the profile.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PageTarget {
    /// The profile.
    pub profile: ProfileSelector,
    /// The page; absent means the active page.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub page: Option<PageId>,
}

/// Reference of a node in the page model (`f<frame>:n<node>`), stable while its document lives.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(transparent)]
pub struct NodeRef(#[schemars(regex(pattern = r"^f[0-9]+:n[0-9]+$"))] pub String);

/// How a call finds an element.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum ElementLocator {
    /// A node reference from the page model.
    Ref(NodeRef),
    /// A selector of the page model's query language (`css:`, `xpath:`, `text:`, `role:`).
    Selector(#[schemars(length(min = 1, max = 4096))] String),
}

/// Params that name an element of a page.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ElementTarget {
    /// The profile.
    pub profile: ProfileSelector,
    /// The page; absent means the active page.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub page: Option<PageId>,
    /// The element.
    pub element: ElementLocator,
}
