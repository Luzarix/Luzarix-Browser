//! `device.battery_matches_screen` (warning): a battery comes with a built-in screen (a laptop) and a built-in screen with a battery.

use crate::context::{Context, describe, finding};
use crate::rules::Check;
use lb_profile_schema::device::battery::Battery;
use lb_profile_schema::validation::{Finding, Level, Rule};

/// The rule.
#[derive(Debug)]
pub struct This;

impl Check for This {
    fn rule(&self) -> Rule {
        describe(
            "device.battery_matches_screen",
            Level::Warning,
            &["device.battery", "device.screens"],
        )
    }

    fn check(&self, context: &Context<'_>) -> Vec<Finding> {
        let device = &context.profile.device;
        let battery = matches!(device.battery, Battery::Present(_));
        let internal = device.screens.iter().any(|s| s.internal);
        if battery != internal {
            return vec![finding(
                &self.rule(),
                "device.battery",
                &[
                    ("battery", battery.to_string()),
                    ("internal_screen", internal.to_string()),
                ],
            )];
        }
        Vec::new()
    }
}
