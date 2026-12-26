//! `screen.color_depth_fits_hdr` (warning): Chrome on Windows tells 30 bits of colour where HDR is on and 24 everywhere
//! else (`ui/display/win/screen_win.cc`), so the depth and the answer about HDR belong together.

use lb_profile_schema::device::os::OsName;
use lb_profile_schema::validation::{Finding, Level, Rule};

use crate::context::{Context, describe, finding};
use crate::rules::Check;

/// The rule.
#[derive(Debug)]
pub struct This;

const HDR_BITS: u8 = 30;

impl Check for This {
    fn rule(&self) -> Rule {
        describe(
            "screen.color_depth_fits_hdr",
            Level::Warning,
            &["device.screens", "device.os.name"],
        )
    }

    fn check(&self, context: &Context<'_>) -> Vec<Finding> {
        let device = &context.profile.device;
        if device.os.name != OsName::Windows {
            return Vec::new();
        }
        let screens = device.screens.iter().enumerate();
        screens
            .filter(|(_, screen)| (screen.color_depth == HDR_BITS) != screen.hdr)
            .map(|(index, screen)| {
                finding(
                    &self.rule(),
                    &format!("device.screens[{index}].color_depth"),
                    &[("bits", screen.color_depth.to_string())],
                )
            })
            .collect()
    }
}
