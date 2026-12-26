//! `memory.enough_for_os` (warning): Windows 11 does not install on less than 4 GB.

use lb_profile_schema::device::os::OsName;
use lb_profile_schema::validation::{Finding, Level, Rule};

use crate::context::{Context, describe, finding};
use crate::rules::Check;

/// The rule.
#[derive(Debug)]
pub struct This;

/// What Windows 11 needs, in GB.
const LEAST: u16 = 4;

impl Check for This {
    fn rule(&self) -> Rule {
        describe(
            "memory.enough_for_os",
            Level::Warning,
            &["device.memory_gb", "device.os.version"],
        )
    }

    fn check(&self, context: &Context<'_>) -> Vec<Finding> {
        let device = &context.profile.device;
        let windows_11 = device.os.name == OsName::Windows && device.os.version.0 == "11";
        if !windows_11 || device.memory_gb.0 >= LEAST {
            return Vec::new();
        }
        vec![finding(
            &self.rule(),
            "device.memory_gb",
            &[("memory_gb", device.memory_gb.0.to_string())],
        )]
    }
}
