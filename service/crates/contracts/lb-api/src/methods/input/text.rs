//! `input.text`.

use lb_rpc::Empty;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::common::selectors::{PageId, ProfileSelector};

lb_rpc::method!(
    /// Types text into the focused element: key by key with the typing rhythm of natural mode, or as one commit.
    InputText, "input.text", TextParams => Empty
);

/// Params of `input.text`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct TextParams {
    /// The profile.
    pub profile: ProfileSelector,
    /// The page; absent means the active page.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub page: Option<PageId>,
    /// The text.
    #[schemars(length(min = 1, max = 65536))]
    pub text: String,
    /// Key by key with natural timing; the profile's behaviour by default.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub humanize: Option<bool>,
}
