//! `catalog.references_exist` (error): the GPU, font and voice sets are in the catalogue in the pinned version.

use lb_profile_schema::validation::{Finding, Level, Rule};

use crate::context::{Context, describe, finding};
use crate::rules::Check;

/// The rule.
#[derive(Debug)]
pub struct This;

impl Check for This {
    fn rule(&self) -> Rule {
        describe(
            "catalog.references_exist",
            Level::Error,
            &["device.gpu", "device.fonts", "device.voices"],
        )
    }

    fn check(&self, context: &Context<'_>) -> Vec<Finding> {
        let device = &context.profile.device;
        let catalog = context.catalog;
        let mut found = Vec::new();
        let rule = self.rule();
        if catalog.gpu(&device.gpu).is_none() {
            found.push(finding(
                &rule,
                "device.gpu",
                &[("set", device.gpu.set.0.clone())],
            ));
        }
        if catalog.font_families(&device.fonts).is_none() {
            found.push(finding(
                &rule,
                "device.fonts",
                &[("set", device.fonts.set.0.clone())],
            ));
        }
        if catalog.voices(&device.voices).is_none() {
            found.push(finding(
                &rule,
                "device.voices",
                &[("set", device.voices.set.0.clone())],
            ));
        }
        found
    }
}
