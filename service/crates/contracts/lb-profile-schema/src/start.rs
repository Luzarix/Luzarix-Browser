//! What happens when a profile starts.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// Start settings of a profile.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Start {
    /// Where the window lives.
    #[serde(default)]
    pub window_mode: WindowMode,
    /// Continue where the profile stopped: tabs come back and session cookies survive a stop. Keep it on: without it
    /// Chromium deletes session cookies at exit, and many sites lose the sign-in after a stop or a transfer.
    #[serde(default = "on")]
    pub restore_session: bool,
    /// Pages opened at start (after the restored tabs).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[schemars(length(max = 20))]
    pub urls: Vec<StartUrl>,
    /// Installed extensions that are on; every other installed one is off.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[schemars(length(max = 64))]
    pub extensions: Vec<ExtensionId>,
}

impl Default for Start {
    fn default() -> Self {
        Self {
            window_mode: WindowMode::default(),
            restore_session: true,
            urls: Vec::new(),
            extensions: Vec::new(),
        }
    }
}

fn on() -> bool {
    true
}

/// Where the browser window lives. There is no headless mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum WindowMode {
    /// The same window code without a window on the desktop; frames go to API clients only.
    #[default]
    Offscreen,
    /// A normal window on the desktop.
    Visible,
}

/// An `http` or `https` URL, up to 2048 characters.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(transparent)]
pub struct StartUrl(
    #[schemars(length(max = 2048), regex(pattern = r"^https?://[^\s]+$"))]
    pub String,
);

/// A Chrome extension id: 32 letters `a`–`p`.
#[derive(
    Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, JsonSchema,
)]
#[serde(transparent)]
pub struct ExtensionId(#[schemars(regex(pattern = r"^[a-p]{32}$"))] pub String);
