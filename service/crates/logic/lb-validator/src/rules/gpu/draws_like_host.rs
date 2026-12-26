//! `gpu.draws_like_host` (warning): the claimed GPU has the architecture of this computer's and is not noticeably faster.
//! Every picture and computation a page reads back comes from the real card, and cards of one architecture give the same
//! (ADR 0015).

use lb_catalog::collected::gpu_name;
use lb_catalog::host_gpu::{draws_like, vendor_fits};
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
        if !vendor_fits(gpu, &adapters) || draws_like(gpu, context.catalog, &adapters) {
            return Vec::new();
        }
        let own = context.catalog.own_gpu();
        let read = own.map(|own| gpu_name(&own.unmasked_renderer));
        let named = || host.gpus.first().map(|g| g.name.clone());
        let real = read.or_else(named).unwrap_or_default();
        vec![finding(
            &self.rule(),
            "device.gpu",
            &[("gpu", gpu_name(&gpu.unmasked_renderer)), ("host", real)],
        )]
    }
}
