//! Pointer moves: the samples a mouse reports on the way to a target — the duration from [`fitts`], the path from
//! [`bezier`], the speed along it from [`minimum_jerk`], an overshoot and its correction from [`overshoot`], and the
//! [`tremor`] of the hand on the way (never at the end).

pub mod bezier;
pub mod fitts;
pub mod minimum_jerk;
pub mod overshoot;
pub mod tremor;

use crate::geometry::Point;
use crate::noise::Noise;
use crate::preset::Preset;
use bezier::Curve;
use minimum_jerk::{progress, warp};
use tremor::Tremor;

/// A pointer position at a time of the move.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Sample {
    /// Milliseconds from the start of the move.
    pub at_ms: f64,
    /// Where the pointer is.
    pub point: Point,
}

/// The samples of a move from `from` to `to`, a target `width` CSS px wide; the last one is exactly `to`. Direct
/// input (or no distance) is one sample at the target.
pub fn plan_move(
    from: Point,
    to: Point,
    width: f64,
    preset: &Preset,
    noise: &mut Noise,
) -> Vec<Sample> {
    if !preset.natural || from.distance(to) < 0.5 {
        return vec![Sample {
            at_ms: 0.0,
            point: to,
        }];
    }
    let aims = overshoot::aims(from, to, preset, noise);
    let mut samples = Vec::new();
    let (mut start, mut begin) = (from, 0.0);
    for (index, aim) in aims.iter().enumerate() {
        let last = index + 1 == aims.len();
        // The ballistic part aims at a wide region; the correction at the target itself.
        let aim_width = if last { width } else { width * 4.0 };
        let bend = if index == 0 {
            preset.bend
        } else {
            preset.bend * 0.3
        };
        let distance = start.distance(*aim);
        let duration = if index == 0 {
            fitts::duration_ms(distance, aim_width, preset, noise)
        } else {
            fitts::correction_ms(distance, aim_width, preset, noise)
        };
        submovement(
            start,
            *aim,
            bend,
            (begin, duration),
            preset,
            noise,
            &mut samples,
        );
        begin += duration;
        if !last {
            begin += noise.lognormal(60.0, 0.3);
        }
        start = *aim;
    }
    if let Some(end) = samples.last_mut() {
        end.point = to;
    }
    samples
}

/// One submovement along a bowed curve, sampled every pointer interval.
fn submovement(
    from: Point,
    to: Point,
    bend: f64,
    (begin, duration): (f64, f64),
    preset: &Preset,
    noise: &mut Noise,
    out: &mut Vec<Sample>,
) {
    let curve = Curve::bowed(from, to, bend, noise);
    let peak = noise.between(0.38, 0.48);
    let tremor = Tremor::draw(noise);
    let steps = (duration / preset.pointer_interval_ms).ceil().max(1.0) as u32;
    for step in 1..=steps {
        let tau = f64::from(step) / f64::from(steps);
        let point = curve.at(progress(warp(tau, peak)));
        let (dx, dy) = if step == steps {
            (0.0, 0.0)
        } else {
            tremor.at(tau * duration)
        };
        out.push(Sample {
            at_ms: begin + tau * duration,
            point: point.offset(dx, dy),
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use lb_profile_schema::Seed;

    #[test]
    fn direct_input_jumps_and_natural_input_arrives_exactly() {
        let mut noise = Noise::from_seed(&Seed::from_bytes([1; Seed::LEN]));
        let (from, to) = (Point::at(5.0, 5.0), Point::at(605.0, 305.0));
        let direct = Preset {
            natural: false,
            ..Preset::natural()
        };
        assert_eq!(plan_move(from, to, 40.0, &direct, &mut noise).len(), 1);
        let samples = plan_move(from, to, 40.0, &Preset::natural(), &mut noise);
        assert!(samples.len() > 20);
        assert_eq!(samples.last().map(|s| s.point), Some(to));
        assert!(samples.windows(2).all(|w| w[0].at_ms < w[1].at_ms));
    }
}
