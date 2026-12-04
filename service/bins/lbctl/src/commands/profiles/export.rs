//! `lbctl profiles export` → `profiles.export`.

use clap::Args;
use serde_json::{Value, json};

use crate::commands::absolute;

/// Write stopped profiles to one encrypted, signed `.lbprofile` file.
#[derive(Debug, Args)]
pub(crate) struct ExportArgs {
    /// Profile ids or names.
    #[arg(required = true)]
    pub(crate) profiles: Vec<String>,
    /// File to write.
    #[arg(short = 'o', long = "out")]
    pub(crate) out: String,
    /// Recipient codes (`lbr1…`); the file opens only at these managers.
    #[arg(long = "for", required_unless_present = "password")]
    pub(crate) recipients: Vec<String>,
    /// Protect with a password instead (pass it on by another channel).
    #[arg(long, conflicts_with = "recipients")]
    pub(crate) password: Option<String>,
    /// Keep a working copy here (default: hand the profiles over).
    #[arg(long)]
    pub(crate) copy: bool,
    /// Include caches ("exact copy"; much larger).
    #[arg(long)]
    pub(crate) exact: bool,
    /// Leave the proxy out.
    #[arg(long)]
    pub(crate) no_proxy: bool,
    /// Leave a site's data out (its sign-in will most likely be lost).
    #[arg(long = "exclude-site")]
    pub(crate) exclude_sites: Vec<String>,
}

impl ExportArgs {
    /// The API request.
    pub(crate) fn request(&self) -> (&'static str, Value) {
        let protect = match &self.password {
            Some(password) => json!({"password": password}),
            None => json!({"recipients": self.recipients}),
        };
        let params = json!({
            "profiles": self.profiles,
            "to": absolute(&self.out),
            "include": {"caches": self.exact, "proxy": !self.no_proxy},
            "protect": protect,
            "mode": if self.copy { "copy" } else { "move" },
            "exclude_sites": self.exclude_sites,
        });
        ("profiles.export", params)
    }
}
