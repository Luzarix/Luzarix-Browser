//! Automation interfaces of a profile.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// Automation settings. The service drives the engine over its own control channel; CDP is extra and opt-in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Automation {
    /// Open the hardened Chrome DevTools Protocol endpoint for this profile (for Playwright, Puppeteer and the like).
    #[serde(default)]
    pub cdp: bool,
}
