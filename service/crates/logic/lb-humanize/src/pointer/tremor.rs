//! The tremor of a hand on a mouse: a swing of 8–12 Hz, a fraction of a pixel wide (physiological tremor; Elble and
//! Koller 1990). It is slow against the samples of a mouse, so neighbours follow each other: independent noise at
//! every sample would make the pointer jump a pixel to and fro, which no hand does.

use crate::noise::Noise;

/// One swing along an axis.
#[derive(Debug, Clone, Copy)]
struct Swing {
    pixels: f64,
    /// Radians in a millisecond.
    pace: f64,
    phase: f64,
}

impl Swing {
    fn draw(noise: &mut Noise) -> Swing {
        Swing {
            pixels: noise.between(0.15, 0.45),
            pace: noise.between(8.0, 12.0) * std::f64::consts::TAU / 1000.0,
            phase: noise.between(0.0, std::f64::consts::TAU),
        }
    }

    fn at(&self, ms: f64) -> f64 {
        self.pixels * (self.phase + self.pace * ms).sin()
    }
}

/// The tremor during one movement.
#[derive(Debug, Clone, Copy)]
pub struct Tremor {
    across: Swing,
    down: Swing,
}

impl Tremor {
    /// The tremor of the next movement.
    pub fn draw(noise: &mut Noise) -> Tremor {
        Tremor {
            across: Swing::draw(noise),
            down: Swing::draw(noise),
        }
    }

    /// How far aside the hand is `ms` after the start, px.
    pub fn at(&self, ms: f64) -> (f64, f64) {
        (self.across.at(ms), self.down.at(ms))
    }
}
