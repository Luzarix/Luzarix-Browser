//! `gpu.drawn_by_a_card` (warning): the computer has a graphics card at all. Many rented servers have none: software draws
//! the pages there, slowly and with other pixels than any card.

use lb_catalog::collected::gpu_name;
use lb_catalog::host_gpu::no_card;
use lb_profile_schema::validation::{Finding, Level, Rule};

use crate::context::{Context, describe, finding};
use crate::rules::Check;

/// The rule.
#[derive(Debug)]
pub struct This;

impl Check for This {
    fn rule(&self) -> Rule {
        describe("gpu.drawn_by_a_card", Level::Warning, &["device.gpu"])
    }

    fn check(&self, context: &Context<'_>) -> Vec<Finding> {
        let without = context.host.is_some_and(|host| no_card(&host.adapters()));
        let claimed = context.catalog.gpu(&context.profile.device.gpu);
        let Some(gpu) = claimed.filter(|_| without) else {
            return Vec::new();
        };
        let name = gpu_name(&gpu.unmasked_renderer);
        vec![finding(&self.rule(), "device.gpu", &[("gpu", name)])]
    }
}
