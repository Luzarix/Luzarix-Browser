//! `os.foreign_os` (warning): the profile presents another OS than the computer runs: fonts, text rasterisation and GPU drivers stay weak signals (§5.6).

use lb_profile_schema::validation::{Finding, Level, Rule};

use crate::context::os_name;

/// What stays different when a computer presents another OS (plan §5.6).
pub const WEAK_SIGNALS: &[&str] = &[
    "font glyph shapes",
    "text rasterisation",
    "GPU driver behaviour",
    "OS-specific APIs",
];
use crate::context::{Context, describe, finding};
use crate::rules::Check;

/// The rule.
#[derive(Debug)]
pub struct This;

impl Check for This {
    fn rule(&self) -> Rule {
        describe("os.foreign_os", Level::Warning, &["device.os.name"])
    }

    fn check(&self, context: &Context<'_>) -> Vec<Finding> {
        let profile_os = context.profile.device.os.name;
        match context.host_os {
            Some(host) if host != profile_os => vec![finding(
                &self.rule(),
                "device.os.name",
                &[
                    ("os", os_name(profile_os).into()),
                    ("host", os_name(host).into()),
                    ("signals", WEAK_SIGNALS.join(", ")),
                ],
            )],
            _ => Vec::new(),
        }
    }
}
