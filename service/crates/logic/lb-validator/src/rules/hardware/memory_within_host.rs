//! `hardware.memory_within_host` (warning): on a computer with less than 8 GB a page reads the real memory from the limit
//! of the JavaScript heap, which the engine can lower to the claimed memory's but not raise.

use lb_profile_schema::validation::{Finding, Level, Rule};

use crate::context::{Context, describe, finding};
use crate::rules::Check;

/// The rule.
#[derive(Debug)]
pub struct This;

/// From this much on, in GB, V8 gives every page the same limit.
const FULL_HEAP: u16 = 8;
/// The smallest computers have 4 GB and may see 3 of them: their graphics keep a part.
const SMALLEST: u16 = 4;

impl Check for This {
    fn rule(&self) -> Rule {
        describe(
            "hardware.memory_within_host",
            Level::Warning,
            &["device.memory_gb"],
        )
    }

    fn check(&self, context: &Context<'_>) -> Vec<Finding> {
        let real = context.host.map_or(0, |host| host.memory_gb);
        let claimed = context.profile.device.memory_gb.0;
        if real == 0 || real >= FULL_HEAP || claimed <= real.max(SMALLEST) {
            return Vec::new();
        }
        vec![finding(
            &self.rule(),
            "device.memory_gb",
            &[
                ("memory_gb", claimed.to_string()),
                ("host_gb", real.to_string()),
            ],
        )]
    }
}
