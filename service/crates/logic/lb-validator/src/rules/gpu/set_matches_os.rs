//! `gpu.set_matches_os` (error): the GPU set was collected on the profile's OS.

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
            "gpu.set_matches_os",
            Level::Error,
            &["device.gpu", "device.os.name"],
        )
    }

    fn check(&self, context: &Context<'_>) -> Vec<Finding> {
        let device = &context.profile.device;
        match context.catalog.gpu(&device.gpu) {
            Some(gpu) if gpu.os != device.os.name => vec![finding(
                &self.rule(),
                "device.gpu",
                &[
                    ("set_os", os_name(gpu.os).into()),
                    ("os", os_name(device.os.name).into()),
                ],
            )],
            _ => Vec::new(),
        }
    }
}
