//! `network.one_computer_an_address` (info): no other profile with as many processors comes from the same address (the
//! same proxy, or this computer's own): a site without cookies takes both for one computer (ADR 0018).

use crate::context::{Context, describe, finding};
use crate::rules::Check;
use lb_profile_schema::validation::{Finding, Level, Rule};

/// The rule.
#[derive(Debug)]
pub struct This;

impl Check for This {
    fn rule(&self) -> Rule {
        describe(
            "network.one_computer_an_address",
            Level::Info,
            &["network.proxy", "device.cpu.cores"],
        )
    }

    fn check(&self, context: &Context<'_>) -> Vec<Finding> {
        match context.twins.at_one_address {
            0 => Vec::new(),
            count => vec![finding(
                &self.rule(),
                "network.proxy",
                &[("count", count.to_string())],
            )],
        }
    }
}
