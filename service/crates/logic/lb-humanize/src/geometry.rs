//! Points of the viewport in CSS pixels.

/// A point.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Point {
    /// Left.
    pub x: f64,
    /// Top.
    pub y: f64,
}

impl Point {
    /// The point (`x`, `y`).
    pub fn at(x: f64, y: f64) -> Point {
        Point { x, y }
    }

    /// Distance to `other`.
    pub fn distance(self, other: Point) -> f64 {
        (other.x - self.x).hypot(other.y - self.y)
    }

    /// The point `t` of the way to `other`.
    pub fn lerp(self, other: Point, t: f64) -> Point {
        Point::at(
            self.x + (other.x - self.x) * t,
            self.y + (other.y - self.y) * t,
        )
    }

    /// This point moved by (`dx`, `dy`).
    pub fn offset(self, dx: f64, dy: f64) -> Point {
        Point::at(self.x + dx, self.y + dy)
    }

    /// Unit vector to the left of the way to `other` (zero when the points coincide).
    pub fn normal_to(self, other: Point) -> (f64, f64) {
        let length = self.distance(other);
        if length < f64::EPSILON {
            return (0.0, 0.0);
        }
        (-(other.y - self.y) / length, (other.x - self.x) / length)
    }
}
