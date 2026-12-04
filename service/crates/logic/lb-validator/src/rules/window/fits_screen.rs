//! `window.fits_screen` (error): the window lies inside the primary screen's available area and has the frame of the OS.

use crate::context::{Context, describe, finding};
use crate::rules::Check;
use lb_profile_schema::device::os::OsName;
use lb_profile_schema::device::window::WindowFrame;
use lb_profile_schema::validation::{Finding, Level, Rule};

/// The rule.
#[derive(Debug)]
pub struct This;

impl Check for This {
    fn rule(&self) -> Rule {
        describe(
            "window.fits_screen",
            Level::Error,
            &["device.window", "device.screens"],
        )
    }

    fn check(&self, context: &Context<'_>) -> Vec<Finding> {
        let device = &context.profile.device;
        let (Some(window), Some(screen)) = (&device.window, device.screens.first()) else {
            return Vec::new();
        };
        let rule = self.rule();
        let mut found = Vec::new();
        let right = i64::from(window.x) + i64::from(window.width);
        let bottom = i64::from(window.y) + i64::from(window.height);
        let inside = window.x >= 0
            && window.y >= 0
            && right <= i64::from(screen.avail_width)
            && bottom <= i64::from(screen.avail_height) + i64::from(screen.avail_top.max(0));
        if !inside {
            found.push(finding(
                &rule,
                "device.window",
                &[
                    ("width", window.width.to_string()),
                    ("height", window.height.to_string()),
                ],
            ));
        }
        let frame_fits = matches!(
            (device.os.name, device.os.version.0.as_str(), window.frame),
            (OsName::Macos, _, WindowFrame::Macos)
                | (OsName::Windows, "11", WindowFrame::Windows11)
                | (OsName::Windows, "10", WindowFrame::Windows10)
        );
        if !frame_fits {
            found.push(finding(&rule, "device.window.frame", &[]));
        }
        found
    }
}
