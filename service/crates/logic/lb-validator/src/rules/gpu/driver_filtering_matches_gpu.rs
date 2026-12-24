//! `gpu.driver_filtering_matches_gpu` (error): only a driver that can force anisotropic filtering on Chrome does it —
//! NVIDIA's, under Direct3D (ADR 0012). No computer with another GPU draws such pictures.

use lb_catalog::collected::gpu_name;
use lb_catalog::driver::forces_filtering;
use lb_profile_schema::validation::{Finding, Level, Rule};

use crate::context::{Context, describe, finding};
use crate::rules::Check;

/// The rule.
#[derive(Debug)]
pub struct This;

impl Check for This {
    fn rule(&self) -> Rule {
        describe(
            "gpu.driver_filtering_matches_gpu",
            Level::Error,
            &["device.graphics_driver", "device.gpu"],
        )
    }

    fn check(&self, context: &Context<'_>) -> Vec<Finding> {
        let device = &context.profile.device;
        match context.catalog.gpu(&device.gpu) {
            Some(gpu) if device.graphics_driver.is_some() && !forces_filtering(gpu) => {
                vec![finding(
                    &self.rule(),
                    "device.graphics_driver",
                    &[("gpu", gpu_name(&gpu.unmasked_renderer))],
                )]
            }
            _ => Vec::new(),
        }
    }
}
