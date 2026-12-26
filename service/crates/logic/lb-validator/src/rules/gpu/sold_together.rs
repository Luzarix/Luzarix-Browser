//! `gpu.sold_together` (warning): the processors, the memory and the screen are those of a computer that was sold with the
//! claimed card (ADR 0015). Every value is common by itself; a site that knows computers sees that they never met.

use lb_catalog::collected::gpu_name;
use lb_catalog::family;
use lb_catalog::records::screens::is_of_size;
use lb_profile_schema::validation::{Finding, Level, Rule};

use crate::context::{Context, describe, finding};
use crate::rules::Check;

/// The rule.
#[derive(Debug)]
pub struct This;

impl Check for This {
    fn rule(&self) -> Rule {
        describe(
            "gpu.sold_together",
            Level::Warning,
            &[
                "device.gpu",
                "device.cpu.cores",
                "device.memory_gb",
                "device.screens",
            ],
        )
    }

    fn check(&self, context: &Context<'_>) -> Vec<Finding> {
        let device = &context.profile.device;
        let Some(gpu) = context.catalog.gpu(&device.gpu) else {
            return Vec::new();
        };
        let Some(sold) = family::sold_in(&context.catalog.gpu_cards, gpu) else {
            return Vec::new();
        };
        let screen = device.screens.first().filter(|screen| {
            let mut sizes = sold.no_screens.iter();
            sizes.any(|size| is_of_size(screen.width, screen.height, screen.dpr, *size))
        });
        let rule = self.rule();
        let found = |field: &str, value: String| {
            let card = gpu_name(&gpu.unmasked_renderer);
            finding(&rule, field, &[("gpu", card), ("value", value)])
        };
        let few = device.cpu.cores < sold.least_cores;
        let little = device.memory_gb.0 < sold.least_memory_gb;
        [
            few.then(|| found("device.cpu.cores", device.cpu.cores.to_string())),
            little.then(|| found("device.memory_gb", format!("{} GB", device.memory_gb.0))),
            screen.map(|s| found("device.screens[0]", format!("{}×{}", s.width, s.height))),
        ]
        .into_iter()
        .flatten()
        .collect()
    }
}
