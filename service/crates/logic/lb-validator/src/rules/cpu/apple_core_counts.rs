//! `cpu.apple_core_counts` (error): Apple Silicon Macs have only the core counts of real Apple chips.

use lb_profile_schema::device::os::{CpuArch, OsName};
use lb_profile_schema::validation::{Finding, Level, Rule};

/// Core counts of Apple M1–M5 chips (base, Pro, Max, Ultra).
pub const APPLE_CORES: &[u16] = &[8, 10, 11, 12, 14, 16, 20, 24, 28, 32];
use crate::context::{Context, describe, finding};
use crate::rules::Check;

/// The rule.
#[derive(Debug)]
pub struct This;

impl Check for This {
    fn rule(&self) -> Rule {
        describe(
            "cpu.apple_core_counts",
            Level::Error,
            &["device.cpu.cores", "device.os"],
        )
    }

    fn check(&self, context: &Context<'_>) -> Vec<Finding> {
        let device = &context.profile.device;
        let apple = device.os.name == OsName::Macos && device.os.arch == CpuArch::Arm64;
        if apple && !APPLE_CORES.contains(&device.cpu.cores) {
            return vec![finding(
                &self.rule(),
                "device.cpu.cores",
                &[("cores", device.cpu.cores.to_string())],
            )];
        }
        Vec::new()
    }
}
