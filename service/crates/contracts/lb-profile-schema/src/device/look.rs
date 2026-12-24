//! How a device looks to a site from outside: the few answers that stay the same for months and that sites tie visits
//! together by, whatever else they ask. Two profiles that look alike are one visitor to such a site when they share
//! an address, even with another GPU, memory or battery (measured on Fingerprint's demo, 2026-12-24).

use super::Device;
use super::text_rendering::TextRendering;
use super::theme::Theme;

/// The look of a device.
#[derive(Debug, Clone, PartialEq)]
pub struct Look {
    cores: u16,
    /// Size, usable size and scale of the primary display.
    screen: Option<([u32; 4], f64)>,
    theme: Theme,
    text_rendering: Option<TextRendering>,
}

impl Look {
    /// The look of `device`.
    pub fn of(device: &Device) -> Look {
        Look {
            cores: device.cpu.cores,
            screen: device.screens.first().map(|screen| {
                let sizes = [
                    screen.width,
                    screen.height,
                    screen.avail_width,
                    screen.avail_height,
                ];
                (sizes, screen.dpr)
            }),
            theme: device.theme,
            text_rendering: device.text_rendering,
        }
    }
}
