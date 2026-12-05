//! Overshoot and correction: a fast move to a far target often lands a little past it (or short of it) and is
//! finished by a small corrective submovement (Meyer et al. 1988). Long moves get an aim point 3–8 % of the distance
//! beyond the target, slightly off the line, and a second short move to the target.

use crate::geometry::Point;
use crate::noise::Noise;
use crate::preset::Preset;

/// The points a move aims at in turn: the target alone, or an overshoot point and then the target.
pub fn aims(from: Point, to: Point, preset: &Preset, noise: &mut Noise) -> Vec<Point> {
    let distance = from.distance(to);
    if distance < preset.overshoot_from_px || !noise.chance(preset.overshoot_chance) {
        return vec![to];
    }
    let past = noise.between(0.03, 0.08);
    let (nx, ny) = from.normal_to(to);
    let aside = distance * 0.02 * noise.gaussian();
    let landing = from.lerp(to, 1.0 + past).offset(nx * aside, ny * aside);
    vec![landing, to]
}

#[cfg(test)]
mod tests {
    use super::*;
    use lb_profile_schema::Seed;

    #[test]
    fn short_moves_never_overshoot_and_long_ones_sometimes_do() {
        let mut noise = Noise::from_seed(&Seed::from_bytes([3; Seed::LEN]));
        let preset = Preset::natural();
        let origin = Point::at(0.0, 0.0);
        for _ in 0..50 {
            assert_eq!(
                aims(origin, Point::at(100.0, 0.0), &preset, &mut noise).len(),
                1
            );
        }
        let long: Vec<usize> = (0..200)
            .map(|_| aims(origin, Point::at(800.0, 0.0), &preset, &mut noise).len())
            .collect();
        let share = long.iter().filter(|n| **n == 2).count() as f64 / 200.0;
        assert!((0.2..0.5).contains(&share), "{share}");
    }
}
