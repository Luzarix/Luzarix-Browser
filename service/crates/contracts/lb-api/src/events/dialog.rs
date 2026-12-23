//! Events of dialogs: those of scripts, the login dialog, and the prompts for permissions.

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
    /// Its message; what a `login` dialog or a `permission` prompt says, in the browser's language.
    pub message: String,
    /// Default text of a `prompt`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub default_text: Option<String>,
    /// Who asks for a `login` or a `permission` (`https://example.com`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub origin: Option<String>,
    /// What a `permission` prompt asks for: a name of `permissions.set`, or Chrome's own (`pointer_lock`).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub permissions: Vec<String>,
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
    Login,
    Permission,
}
