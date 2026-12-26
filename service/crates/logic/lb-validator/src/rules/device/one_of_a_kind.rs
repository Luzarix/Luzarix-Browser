//! `device.one_of_a_kind` (warning): no other profile has the same graphics card, processors and screen: a site without
//! cookies takes both for one computer, whatever address they come from (ADR 0018).

use crate::context::{Context, describe, finding};
use crate::rules::Check;
use lb_profile_schema::validation::{Finding, Level, Rule};

/// The rule.
#[derive(Debug)]
pub struct This;

impl Check for This {
    fn rule(&self) -> Rule {
        describe(
            "device.one_of_a_kind",
            Level::Warning,
            &["device.gpu", "device.cpu.cores", "device.screens[0]"],
        )
    }

    fn check(&self, context: &Context<'_>) -> Vec<Finding> {
        match context.twins.anywhere {
            0 => Vec::new(),
            count => vec![finding(
                &self.rule(),
                "device.gpu",
                &[("count", count.to_string())],
            )],
        }
    }
}
