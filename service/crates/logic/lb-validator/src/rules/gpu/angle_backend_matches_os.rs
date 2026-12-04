//! `gpu.angle_backend_matches_os` (error): the WebGL renderer string has the ANGLE format of the OS: `Direct3D11` / `D3D11` on Windows, `ANGLE Metal Renderer` on macOS.

use crate::context::{Context, describe, finding};
use crate::rules::Check;
use lb_profile_schema::device::os::OsName;
use lb_profile_schema::validation::{Finding, Level, Rule};

/// The rule.
#[derive(Debug)]
pub struct This;

impl Check for This {
    fn rule(&self) -> Rule {
        describe(
            "gpu.angle_backend_matches_os",
            Level::Error,
            &["device.gpu", "device.os.name"],
        )
    }

    fn check(&self, context: &Context<'_>) -> Vec<Finding> {
        let device = &context.profile.device;
        let Some(gpu) = context.catalog.gpu(&device.gpu) else {
            return Vec::new();
        };
        let renderer = &gpu.unmasked_renderer;
        let fits = match device.os.name {
            OsName::Windows => renderer.contains("Direct3D11") || renderer.contains("D3D11"),
            OsName::Macos => renderer.contains("ANGLE Metal Renderer"),
        };
        if fits {
            Vec::new()
        } else {
            vec![finding(
                &self.rule(),
                "device.gpu",
                &[("renderer", renderer.clone())],
            )]
        }
    }
}
