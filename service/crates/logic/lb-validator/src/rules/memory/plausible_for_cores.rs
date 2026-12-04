//! `memory.plausible_for_cores` (warning): memory fits the core count (at least 1 GB per 4 cores, at most 256 GB in a consumer computer).

use lb_profile_schema::validation::{Finding, Level, Rule};

use crate::context::{Context, describe, finding};
use crate::rules::Check;

/// The rule.
#[derive(Debug)]
pub struct This;

impl Check for This {
    fn rule(&self) -> Rule {
        describe(
            "memory.plausible_for_cores",
            Level::Warning,
            &["device.memory_gb", "device.cpu.cores"],
        )
    }

    fn check(&self, context: &Context<'_>) -> Vec<Finding> {
        let device = &context.profile.device;
        let memory = u32::from(device.memory_gb.0);
        let cores = u32::from(device.cpu.cores);
        if memory * 4 < cores || memory > 256 {
            return vec![finding(
                &self.rule(),
                "device.memory_gb",
                &[
                    ("memory_gb", memory.to_string()),
                    ("cores", cores.to_string()),
                ],
            )];
        }
        Vec::new()
    }
}
