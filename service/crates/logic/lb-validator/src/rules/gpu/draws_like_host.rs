//! `gpu.draws_like_host` (warning): the claimed GPU has the architecture of this computer's and is not noticeably faster.
//! Every picture and computation a page reads back comes from the real card, and cards of one architecture give the same
//! (ADR 0015).

use lb_catalog::collected::gpu_name;
use lb_catalog::host_gpu::{family_fits, vendor_fits};
use lb_profile_schema::validation::{Finding, Level, Rule};

use crate::context::{Context, describe, finding};
use crate::rules::Check;

/// The rule.
#[derive(Debug)]
pub struct This;

impl Check for This {
    fn rule(&self) -> Rule {
        describe("gpu.draws_like_host", Level::Warning, &["device.gpu"])
    }

    fn check(&self, context: &Context<'_>) -> Vec<Finding> {
        let Some(host) = context.host else {
            return Vec::new();
        };
        let Some(gpu) = context.catalog.gpu(&context.profile.device.gpu) else {
            return Vec::new();
        };
        let adapters = host.adapters();
        // Another vendor is an error of its own (`hardware.within_host`).
        if !vendor_fits(gpu, &adapters) || family_fits(gpu, &adapters, &context.catalog.gpu_cards) {
            return Vec::new();
        }
        let real = host.gpus.first().map_or(String::new(), |g| g.name.clone());
        vec![finding(
            &self.rule(),
            "device.gpu",
            &[("gpu", gpu_name(&gpu.unmasked_renderer)), ("host", real)],
        )]
    }
}
