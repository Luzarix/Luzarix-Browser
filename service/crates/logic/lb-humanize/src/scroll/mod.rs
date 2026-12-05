//! Scrolling: a [`wheel_mouse`] gives whole notches, a [`trackpad`] fine pixel deltas with inertia. Which one a
//! profile has follows its device model (desktops a mouse, laptops and macOS a trackpad).

pub mod trackpad;
pub mod wheel_mouse;

use crate::noise::Noise;
use crate::preset::Preset;

/// The scrolling device of a profile.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ScrollDevice {
    /// A notched mouse wheel.
    #[default]
    WheelMouse,
    /// A trackpad.
    Trackpad,
}

/// Times (ms) and pixel deltas of a scroll by `distance` px; direct input is one delta.
pub fn plan_scroll(
    distance: f64,
    device: ScrollDevice,
    preset: &Preset,
    noise: &mut Noise,
) -> Vec<(f64, f64)> {
    if !preset.natural {
        return vec![(0.0, distance)];
    }
    match device {
        ScrollDevice::WheelMouse => wheel_mouse::notches(distance, preset, noise),
        ScrollDevice::Trackpad => trackpad::deltas(distance, noise),
    }
}
