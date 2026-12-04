//! `voices.set_matches_os` (error): the voice set belongs to the profile's OS.

use lb_profile_schema::validation::{Finding, Level, Rule};

use crate::context::os_name;
use crate::context::{Context, describe, finding};
use crate::rules::Check;

/// The rule.
#[derive(Debug)]
pub struct This;

impl Check for This {
    fn rule(&self) -> Rule {
        describe(
            "voices.set_matches_os",
            Level::Error,
            &["device.voices", "device.os"],
        )
    }

    fn check(&self, context: &Context<'_>) -> Vec<Finding> {
        let device = &context.profile.device;
        let reference = &device.voices;
        let Some(record) = context
            .catalog
            .voice_sets
            .iter()
            .find(|r| r.id == reference.set && r.version == reference.version)
        else {
            return Vec::new();
        };
        if record.os != device.os.name {
            return vec![finding(
                &self.rule(),
                "device.voices",
                &[
                    ("set", reference.set.0.clone()),
                    ("os", os_name(device.os.name).into()),
                ],
            )];
        }
        Vec::new()
    }
}
