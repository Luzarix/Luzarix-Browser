//! `hardware.within_host` (error): the claimed hardware never exceeds the computer's and stays in its family — a page
//! measures the real CPU and GPU through WebAssembly (features, relaxed SIMD / FMA results, worker scaling), timing and
//! rendering output (register rows 32–35). Cores ≤ the host's, the same processor architecture, a GPU of the host
//! GPU's vendor.

use lb_profile_schema::device::os::CpuArch;
use lb_profile_schema::validation::{Finding, Level, Rule};

use lb_catalog::collected::gpu_vendor as vendor;

use crate::context::{Context, describe, finding};
use crate::rules::Check;

/// The rule.
#[derive(Debug)]
pub struct This;

impl Check for This {
    fn rule(&self) -> Rule {
        describe(
            "hardware.within_host",
            Level::Error,
            &["device.cpu.cores", "device.os.arch", "device.gpu"],
        )
    }

    fn check(&self, context: &Context<'_>) -> Vec<Finding> {
        let Some(host) = context.host else {
            return Vec::new();
        };
        let device = &context.profile.device;
        let rule = self.rule();
        let mut found = Vec::new();
        if host.cores > 0 && device.cpu.cores > host.cores {
            found.push(finding(
                &rule,
                "device.cpu.cores",
                &[
                    ("cores", device.cpu.cores.to_string()),
                    ("host", host.cores.to_string()),
                ],
            ));
        }
        let arch = match device.os.arch {
            CpuArch::X86_64 => "x86_64",
            CpuArch::Arm64 => "arm64",
        };
        if !host.arch.is_empty() && arch != host.arch {
            found.push(finding(
                &rule,
                "device.os.arch",
                &[("arch", arch.into()), ("host", host.arch.into())],
            ));
        }
        let host_vendors: Vec<String> = host
            .gpus
            .iter()
            .map(|g| vendor(g))
            .filter(|v| v != "microsoft")
            .collect();
        if let Some(gpu) = context.catalog.gpu(&device.gpu)
            && !host_vendors.is_empty()
            && !host_vendors.contains(&vendor(&gpu.unmasked_renderer))
        {
            let host_gpu = host.gpus.first().cloned().unwrap_or_default();
            found.push(finding(
                &rule,
                "device.gpu",
                &[("gpu", gpu.unmasked_renderer.clone()), ("host", host_gpu)],
            ));
        }
        found
    }
}
