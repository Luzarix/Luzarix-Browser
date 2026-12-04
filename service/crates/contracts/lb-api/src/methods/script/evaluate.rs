//! `script.evaluate`.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::common::selectors::{PageId, ProfileSelector};

lb_rpc::method!(
    /// Evaluates JavaScript in a page, by default in an isolated world the page cannot see.
    ScriptEvaluate, "script.evaluate", EvaluateParams => EvaluateResult
);

/// Params of `script.evaluate`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct EvaluateParams {
    /// The profile.
    pub profile: ProfileSelector,
    /// The page; absent means the active page.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub page: Option<PageId>,
    /// The expression.
    #[schemars(length(min = 1, max = 1_048_576))]
    pub expression: String,
    /// Isolated world (default) or the page's main world (careless code there is visible to the page).
    #[serde(default)]
    pub world: ScriptWorld,
    /// Wait for a returned promise.
    #[serde(default = "on")]
    pub await_promise: bool,
    /// Time limit (30 s by default).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub timeout_ms: Option<u32>,
}

fn on() -> bool {
    true
}

/// JavaScript world.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum ScriptWorld {
    /// An isolated world with an unrecognisable name.
    #[default]
    Isolated,
    /// The page's own world.
    Main,
}

/// Result of `script.evaluate`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct EvaluateResult {
    /// The value as JSON (`null` for values JSON cannot hold).
    pub value: serde_json::Value,
    /// `typeof` of the value.
    pub r#type: String,
    /// The exception, when one was thrown.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub exception: Option<String>,
}
