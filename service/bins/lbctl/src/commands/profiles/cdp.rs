//! `lbctl profiles cdp` → `automation.cdp.enable` / `automation.cdp.disable`.

use clap::Args;
use serde_json::{Value, json};

/// The address for Playwright, Puppeteer and other clients of the Chrome DevTools Protocol.
#[derive(Debug, Args)]
pub(crate) struct CdpArgs {
    /// Profile id or name (running).
    pub(crate) profile: String,
    /// Close the endpoint instead.
    #[arg(long)]
    pub(crate) off: bool,
}

impl CdpArgs {
    /// The API request.
    pub(crate) fn request(&self) -> (&'static str, Value) {
        let method = if self.off {
            "automation.cdp.disable"
        } else {
            "automation.cdp.enable"
        };
        (method, json!({"profile": self.profile}))
    }
}
