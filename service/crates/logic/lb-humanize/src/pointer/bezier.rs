//! The curve of a hand's path: a cubic Bézier from start to end whose control points sit to one side, so the path
//! bows slightly (wrist and elbow rotate) instead of running straight.

use crate::geometry::Point;
use crate::noise::Noise;

/// A cubic Bézier curve.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Curve {
    /// Start, first control, second control, end.
    pub points: [Point; 4],
}

impl Curve {
    /// A curve from `from` to `to` bowed sideways by up to `bend` of its length, to a side chosen by `noise`.
    pub fn bowed(from: Point, to: Point, bend: f64, noise: &mut Noise) -> Curve {
        let length = from.distance(to);
        let (nx, ny) = from.normal_to(to);
        let side = if noise.chance(0.5) { 1.0 } else { -1.0 };
        let first = side * length * bend * noise.between(0.2, 1.0);
        let second = first * noise.between(0.3, 1.0);
        let c1 = from
            .lerp(to, noise.between(0.2, 0.4))
            .offset(nx * first, ny * first);
        let c2 = from
            .lerp(to, noise.between(0.6, 0.8))
            .offset(nx * second, ny * second);
        Curve {
            points: [from, c1, c2, to],
        }
    }

    /// The point at parameter `t` (0–1).
    pub fn at(&self, t: f64) -> Point {
        let [p0, p1, p2, p3] = self.points;
        let u = 1.0 - t;
        let (a, b, c, d) = (u * u * u, 3.0 * u * u * t, 3.0 * u * t * t, t * t * t);
        Point::at(
            a * p0.x + b * p1.x + c * p2.x + d * p3.x,
            a * p0.y + b * p1.y + c * p2.y + d * p3.y,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use lb_profile_schema::Seed;

    #[test]
    fn the_curve_joins_its_ends() {
        let mut noise = Noise::from_seed(&Seed::from_bytes([7; Seed::LEN]));
        let (from, to) = (Point::at(10.0, 20.0), Point::at(410.0, 220.0));
        let curve = Curve::bowed(from, to, 0.12, &mut noise);
        assert_eq!(curve.at(0.0), from);
        assert!(curve.at(1.0).distance(to) < 1e-9);
    }
}
