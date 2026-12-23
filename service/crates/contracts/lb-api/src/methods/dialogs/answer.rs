//! `dialogs.answer`.

use lb_rpc::Empty;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::common::selectors::{PageId, ProfileSelector};

lb_rpc::method!(
    /// Answers the open dialog of a page (`alert`, `confirm`, `prompt`, `beforeunload`), or its prompt for a permission.
    DialogsAnswer, "dialogs.answer", AnswerParams => Empty
);

/// Params of `dialogs.answer`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct AnswerParams {
    /// The profile.
    pub profile: ProfileSelector,
    /// The page; absent means the active page.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub page: Option<PageId>,
    /// OK or Allow (true), Cancel or Block (false).
    pub accept: bool,
    /// Text entered into a `prompt`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
}
