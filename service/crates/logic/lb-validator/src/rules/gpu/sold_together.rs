//! `gpu.sold_together` (warning): the processors, the memory and the screen are those of a computer that was sold with the
//! claimed card (ADR 0015). Every value is common by itself; a site that knows computers sees that they never met. The
//! graphics of this computer's own processor come with its number of logical processors (ADR 0017).

use lb_catalog::chip::AtHand;
use lb_catalog::collected::gpu_name;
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
        let at_hand = AtHand {
            cores: context.host.map_or(0, |h| h.cores),
            memory_gb: context.host.map_or(0, |h| h.memory_gb),
        };
        let sold = context.catalog.sold_with(gpu, at_hand);
        let chip = context.catalog.chip_cores(gpu, at_hand);
        let screen = device.screens.first().filter(|screen| {
            let mut sizes = sold.iter().flat_map(|sold| &sold.no_screens);
            sizes.any(|size| is_of_size(screen.width, screen.height, screen.dpr, *size))
        });
        let rule = self.rule();
        let found = |field: &str, value: String| {
            let card = gpu_name(&gpu.unmasked_renderer);
            finding(&rule, field, &[("gpu", card), ("value", value)])
        };
        let cores = device.cpu.cores;
        let few = sold.as_ref().is_some_and(|s| cores < s.least_cores);
        let others = few || chip.is_some_and(|chip| cores != chip);
        let little = sold.is_some_and(|s| device.memory_gb.0 < s.least_memory_gb);
        [
            others.then(|| found("device.cpu.cores", cores.to_string())),
            little.then(|| found("device.memory_gb", format!("{} GB", device.memory_gb.0))),
            screen.map(|s| found("device.screens[0]", format!("{}×{}", s.width, s.height))),
        ]
        .into_iter()
        .flatten()
        .collect()
    }
}
