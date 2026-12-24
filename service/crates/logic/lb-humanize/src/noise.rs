//! The draws of natural input: one stream per seed (SplitMix64 of `lb-generator`), with the distributions
//! human timings follow — log-normal for durations, normal for small deviations.

use lb_generator::random::Draws;
use lb_profile_schema::Seed;

/// A stream of draws.
#[derive(Debug, Clone)]
pub struct Noise {
    draws: Draws,
}

impl Noise {
    /// The input stream of `seed`.
    pub fn from_seed(seed: &Seed) -> Noise {
        Noise {
            draws: Draws::new(seed, "behavior.input"),
        }
    }

    /// The stream the habits of the profile's person come from.
    pub(crate) fn for_habits(seed: &Seed) -> Noise {
        Noise {
            draws: Draws::new(seed, "behavior.habits"),
        }
    }

    /// The stream of the `index`-th schedule of `seed`: reproducible, yet two identical actions never move alike.
    pub fn for_schedule(seed: &Seed, index: u64) -> Noise {
        Noise {
            draws: Draws::new(seed, &format!("behavior.input/{index}")),
        }
    }

    /// A number in `[0, 1)`.
    pub fn unit(&mut self) -> f64 {
        self.draws.unit()
    }

    /// True with probability `p`.
    pub fn chance(&mut self, p: f64) -> bool {
        self.draws.chance(p)
    }

    /// A number in `[low, high)`.
    pub fn between(&mut self, low: f64, high: f64) -> f64 {
        low + (high - low) * self.unit()
    }

    /// A standard normal number (Box–Muller).
    pub fn gaussian(&mut self) -> f64 {
        let u = self.unit().max(1e-12);
        let v = self.unit();
        (-2.0 * u.ln()).sqrt() * (std::f64::consts::TAU * v).cos()
    }

    /// A log-normal duration with this median and log-spread, cut to `[median / 4, median × 4]`.
    pub fn lognormal(&mut self, median: f64, sigma: f64) -> f64 {
        (median * (sigma * self.gaussian()).exp()).clamp(median / 4.0, median * 4.0)
    }
}
