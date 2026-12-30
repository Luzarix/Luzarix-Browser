//! `network.tor_is_recognised` (info): the addresses of Tor's exits are public, so a site knows that a visitor comes
//! through Tor, whatever the profile looks like.

use crate::context::{Context, describe, finding};
use crate::rules::Check;
use lb_profile_schema::validation::{Finding, Level, Rule};

/// The rule.
#[derive(Debug)]
pub struct This;

impl Check for This {
    fn rule(&self) -> Rule {
        describe("network.tor_is_recognised", Level::Info, &["network.tor"])
    }

    fn check(&self, context: &Context<'_>) -> Vec<Finding> {
        match context.profile.network.route.tor() {
            Some(_) => vec![finding(&self.rule(), "network.tor", &[])],
            None => Vec::new(),
        }
    }
}
