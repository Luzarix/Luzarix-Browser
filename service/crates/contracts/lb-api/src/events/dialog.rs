//! Events of JavaScript dialogs.

use lb_profile_schema::ProfileId;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::common::selectors::PageId;

/// `dialog.opened`: a page opened a dialog; answer it with `dialogs.answer`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct DialogOpened {
    /// The profile.
    pub profile: ProfileId,
    /// The page.
    pub page: PageId,
    /// Kind.
    pub kind: DialogKind,
    /// Its message.
    pub message: String,
    /// Default text of a `prompt`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub default_text: Option<String>,
}
lb_rpc::event!(DialogOpened, "dialog.opened");

/// Kind of dialog.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
#[allow(missing_docs)]
pub enum DialogKind {
    Alert,
    Confirm,
    Prompt,
    Beforeunload,
}
