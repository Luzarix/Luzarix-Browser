//! A trackpad: pixel deltas at the display's 60 Hz — a swipe of 6–12 frames that speeds up, then inertia that
//! decays exponentially (time constant ~325 ms, as macOS and precision touchpads) — for at most ~1200 px per swipe;
//! longer distances take several swipes.

use crate::noise::Noise;

/// One frame at 60 Hz, ms.
const FRAME_MS: f64 = 1000.0 / 60.0;
/// Largest distance of one swipe, px.
const SWIPE_PX: f64 = 1200.0;

/// Times (ms from the start) and deltas for `distance` px (sign = direction); the deltas add up to `distance`.
pub fn deltas(distance: f64, noise: &mut Noise) -> Vec<(f64, f64)> {
    let swipes = (distance.abs() / SWIPE_PX).ceil().max(1.0) as u32;
    let share = distance / f64::from(swipes);
    let mut out = Vec::new();
    let mut at = 0.0;
    for index in 0..swipes {
        if index > 0 {
            at += noise.lognormal(220.0, 0.3);
        }
        at = swipe(share, at, noise, &mut out);
    }
    // Each swipe rounds its share to whole pixels; the last delta takes what is left (under a pixel per swipe).
    let total: f64 = out.iter().map(|(_, delta)| delta).sum();
    if let Some(last) = out.last_mut() {
        last.1 += distance - total;
    }
    out
}

/// One swipe of `distance` starting at `at`; returns its end time.
fn swipe(distance: f64, mut at: f64, noise: &mut Noise, out: &mut Vec<(f64, f64)>) -> f64 {
    let push_frames = 6 + (noise.unit() * 7.0) as u32;
    let decay = (-FRAME_MS / noise.lognormal(325.0, 0.15)).exp();
    // Weights: rising during the push, then the geometric tail of the inertia until it is under half a pixel.
    let mut weights: Vec<f64> = (1..=push_frames)
        .map(|frame| f64::from(frame) / f64::from(push_frames))
        .collect();
    let mut weight = 1.0;
    while weight > 0.004 {
        weight *= decay;
        weights.push(weight);
    }
    let sum: f64 = weights.iter().sum();
    // Whole pixels from the rounded running total, so the rounding never adds up.
    let (mut covered, mut sent) = (0.0, 0.0);
    for weight in weights {
        covered += distance * weight / sum;
        let delta = covered.round() - sent;
        if delta != 0.0 {
            out.push((at, delta));
            sent += delta;
        }
        at += FRAME_MS;
    }
    at
}
