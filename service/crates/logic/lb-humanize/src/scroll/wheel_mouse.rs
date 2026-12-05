//! A notched mouse wheel: whole notches (100 px each in Chrome on Windows), rolled in flicks of 2–7 notches 25–90 ms
//! apart, with a pause of a quarter second or so between flicks while the finger goes back.

use crate::noise::Noise;
use crate::preset::Preset;

/// Times (ms from the start) and deltas of the notches for `distance` px (sign = direction).
pub fn notches(distance: f64, preset: &Preset, noise: &mut Noise) -> Vec<(f64, f64)> {
    let count = (distance.abs() / preset.wheel_notch_px).round().max(1.0) as u32;
    let delta = preset.wheel_notch_px * distance.signum();
    let mut out = Vec::with_capacity(count as usize);
    let mut at = 0.0;
    let mut left_in_flick = 0u32;
    for index in 0..count {
        if left_in_flick == 0 {
            if index > 0 {
                at += noise.lognormal(260.0, 0.35);
            }
            left_in_flick = 2 + (noise.unit() * 6.0) as u32;
        } else {
            at += noise.lognormal(45.0, 0.3).clamp(25.0, 90.0);
        }
        left_in_flick -= 1;
        out.push((at, delta));
    }
    out
}
