//! `network.rules.set`.

use std::collections::BTreeMap;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::common::selectors::ProfileSelector;
use crate::methods::storage::clear::Count;

lb_rpc::method!(
    /// Replaces the request rules of a profile: block, or change request headers.
    NetworkRulesSet, "network.rules.set", RulesSetParams => Count
);

/// Params of `network.rules.set`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RulesSetParams {
    /// The profile.
    pub profile: ProfileSelector,
    /// The rules, first match wins; empty removes all.
    pub rules: Vec<NetworkRule>,
}

/// A request rule.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct NetworkRule {
    /// URL pattern (`*` matches any text).
    pub url_pattern: String,
    /// What to do.
    pub action: RuleAction,
}

/// What a rule does.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[serde(rename_all = "snake_case")]
pub enum RuleAction {
    /// The request fails.
    Block,
    /// Request headers to set (or remove, with an empty value).
    SetHeaders(BTreeMap<String, String>),
}
