//! `screen.dpr_typical_for_os` (warning): device pixel ratios are typical for the OS: 2 on macOS, 1–3 in Windows' scaling steps.

use lb_profile_schema::device::os::OsName;
use lb_profile_schema::validation::{Finding, Level, Rule};

/// Windows display scaling steps.
pub const WINDOWS_STEPS: &[f64] = &[1.0, 1.25, 1.5, 1.75, 2.0, 2.25, 2.5, 3.0];
use crate::context::{Context, describe, finding};
use crate::rules::Check;

/// The rule.
#[derive(Debug)]
pub struct This;

impl Check for This {
    fn rule(&self) -> Rule {
        describe(
            "screen.dpr_typical_for_os",
            Level::Warning,
            &["device.screens", "device.os.name"],
        )
    }

    fn check(&self, context: &Context<'_>) -> Vec<Finding> {
        let device = &context.profile.device;
        let mut found = Vec::new();
        for (index, screen) in device.screens.iter().enumerate() {
            let typical = match device.os.name {
                OsName::Macos => screen.dpr == 2.0,
                OsName::Windows => WINDOWS_STEPS.contains(&screen.dpr),
            };
            if !typical {
                found.push(finding(
                    &self.rule(),
                    &format!("device.screens[{index}].dpr"),
                    &[("dpr", screen.dpr.to_string())],
                ));
            }
        }
        found
    }
}
