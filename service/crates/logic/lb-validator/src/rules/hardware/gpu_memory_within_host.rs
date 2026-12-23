//! `hardware.gpu_memory_within_host` (warning): the claimed GPU has no more video memory than this computer's. What a
//! page can allocate and how fast large textures are show the real size; it is a warning, because the answer stays
//! unclear to the page and the catalogue may have no smaller set of the vendor.

use lb_catalog::host_gpu::memory_fits;
use lb_profile_schema::validation::{Finding, Level, Rule};

use crate::context::{Context, describe, finding};
use crate::rules::Check;

/// The rule.
#[derive(Debug)]
pub struct This;

impl Check for This {
    fn rule(&self) -> Rule {
        describe(
            "hardware.gpu_memory_within_host",
            Level::Warning,
            &["device.gpu"],
        )
    }

    fn check(&self, context: &Context<'_>) -> Vec<Finding> {
        let Some(host) = context.host else {
            return Vec::new();
        };
        let Some(gpu) = context.catalog.gpu(&context.profile.device.gpu) else {
            return Vec::new();
        };
        if memory_fits(gpu, &host.adapters()) {
            return Vec::new();
        }
        let claimed = gpu.vram_mb.unwrap_or_default().to_string();
        let real = host.gpus.iter().filter_map(|g| g.memory_mb).max();
        vec![finding(
            &self.rule(),
            "device.gpu",
            &[
                ("memory_mb", claimed),
                ("host_mb", real.unwrap_or_default().to_string()),
            ],
        )]
    }
}
